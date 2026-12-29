// codechi:test rit
use super::*;

/// S-251 composition pull, ordering and receipt: `CorpusKitSync::pull` runs the engine's public pull,
/// then the corpus's public cleanup, and returns the engine's receipt unchanged. The held erasure of
/// S is reconciled by the time the call returns, so no covered chunk remains on the recall reader.
#[test]
fn composition_pull_returns_the_engine_receipt_after_reconciliation() {
    let _guard = shared_lock();
    let estate = Estate::open("composition-pull");
    let corpus = estate.corpus();
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).expect("ingest S");
    corpus.ingest(TEXT_T, SOURCE_T, T_INGEST).expect("ingest T");
    let covered = chunk_ids(&estate.storage, SOURCE_S);
    hold_erasure_of(&estate.storage, SOURCE_S, "composition-pull-elsewhere", T_EXPUNGE);
    let pulls = Arc::new(AtomicUsize::new(0));
    let mut engine = PullProbe { pulls: Arc::clone(&pulls) };

    let receipt = CorpusKitSync::pull(&mut engine, &corpus).expect("the composition pull completes");
    assert_eq!(pulls.load(Ordering::SeqCst), 1, "the engine's pull runs once");
    assert_eq!(receipt.pushed, 2, "the engine's pushed count is returned unchanged");
    assert_eq!(receipt.pulled, 3, "the engine's pulled count is returned unchanged");
    assert_eq!(receipt.conflicts, 1, "the engine's conflict count is returned unchanged");
    assert_eq!(receipt.timestamp_secs, 7, "the engine's timestamp is returned unchanged");
    assert!(
        recall_ids(&corpus).iter().all(|id| !covered.contains(id)),
        "the reconciliation ran before the pull returned: no covered chunk is recalled"
    );
    assert!(readable_sources(&corpus).contains(&SOURCE_T.to_string()), "the unaffected T stays readable");
}

/// S-251 composition pull, failure: an interrupted cleanup propagates out of `CorpusKitSync::pull` as
/// an error, and the covered hits stay hidden on the recall reader. The engine's pull has already run,
/// so the failure is the cleanup's. The spy proves the injected vector write fired.
#[test]
fn composition_pull_propagates_interrupted_cleanup_and_keeps_covered_hits_hidden() {
    let _guard = shared_lock();
    let estate = Estate::open("composition-pull-fault");
    let log = Arc::new(WriteLog::default());
    let storage = faulting(&estate.storage, &log);
    let corpus = Corpus::open(Arc::clone(&storage), EmbeddingModelConfig::Deterministic).expect("open corpus");
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).expect("ingest S");
    corpus.ingest(TEXT_T, SOURCE_T, T_INGEST).expect("ingest T");
    let covered = chunk_ids(&storage, SOURCE_S);
    hold_erasure_of(&estate.storage, SOURCE_S, "composition-pull-fault-elsewhere", T_EXPUNGE);
    let pulls = Arc::new(AtomicUsize::new(0));
    let mut engine = PullProbe { pulls: Arc::clone(&pulls) };

    log.arm("vectors");
    let outcome = CorpusKitSync::pull(&mut engine, &corpus);
    log.disarm();
    assert!(log.faults() >= 1, "the injected vector write fired during the composition's cleanup");
    assert!(outcome.is_err(), "the interrupted cleanup propagates out of the composition pull");
    assert_eq!(pulls.load(Ordering::SeqCst), 1, "the engine pulled before the cleanup failed");
    assert!(
        recall_ids(&corpus).iter().all(|id| !covered.contains(id)),
        "covered chunks stay hidden on the recall reader after the failed pull"
    );
}

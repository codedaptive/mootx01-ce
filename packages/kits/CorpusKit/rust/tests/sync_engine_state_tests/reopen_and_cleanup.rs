// codechi:test rit
use super::*;

/// S-259 reopen: a durable Initialized record survives a restart, but the reopened storage has not
/// declared the Federation side schema. Expunge refuses closed and writes nothing until the public
/// enable runs on the reopened instance; after that enable and a disable, expunge fences the
/// covered keys.
#[test]
fn initialized_disabled_reopen_requires_public_initialization_or_refuses_closed() {
    let _guard = shared_lock();
    let estate = Estate::open("reopen-initialized");
    let mut engine = federation_engine();
    CorpusKitSync::enable(
        &mut engine,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&estate.storage),
    )
    .expect("enable the federation engine");
    estate.corpus().ingest(TEXT_S, SOURCE_S, T_INGEST).expect("ingest S");
    engine.disable().expect("disable the federation engine");
    drop(engine);

    let estate = estate.reopen();
    assert_eq!(
        federation_state(&estate.storage),
        Some(CorpusSyncEngineInitializationState::Initialized),
        "the Initialized record survives the reopen"
    );
    let corpus = estate.corpus();
    let keys = chunk_ids(&estate.storage, SOURCE_S);
    match corpus.expunge(SOURCE_S, T_EXPUNGE) {
        Err(CorpusKitError::StoreUnavailable(_)) => {}
        other => panic!("an unattached reopen refuses expunge with an operational error, got {other:?}"),
    }
    assert!(
        CorpusErasureStore::new(Arc::clone(&estate.storage)).erasure_stamp(SOURCE_S).expect("read").is_none(),
        "the refused expunge writes no erasure"
    );
    assert_eq!(chunk_ids(&estate.storage, SOURCE_S), keys, "the refused expunge writes no chunk change");

    let mut reopened = federation_engine();
    CorpusKitSync::enable(
        &mut reopened,
        CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE),
        Arc::clone(&estate.storage),
    )
    .expect("the public enable runs on the reopened instance");
    reopened.disable().expect("disable the reopened engine");
    corpus.expunge(SOURCE_S, T_EXPUNGE).expect("expunge after public initialization");
    assert_eq!(
        newly_fenced(&estate.storage, "chunks", &keys),
        0,
        "the covered keys are fenced at expunge after public initialization (S-256 item 1)"
    );
}

/// S-251 cleanup, exact ids and never the whole source. Old S (`old_covered`) is under the held
/// erasure at T_EXPUNGE. Newer S (`newer`) is re-added after that erasure, so its identity is
/// frontier-named and it is not covered. A lower erasure receipt then arrives, and it scrubs no newer
/// chunk. A cleanup that fails partway keeps old S hidden on every reader while newer S stays
/// readable. The retry removes exactly the old covered ids from BM25, the recall map and every held
/// model's vectors in every generation; newer S, the unaffected T and the later live U stay. A reopened retry is
/// idempotent. The erasures are held through the inbound seam (a direct fixture, not transport proof).
#[test]
fn s251_interrupted_cleanup_remains_hidden_and_retry_removes_exact_ids_across_all_models() {
    let _guard = shared_lock();
    let estate = Estate::open("s251-interrupted");
    let log = Arc::new(WriteLog::default());
    let trace: Trace = Arc::new(Mutex::new(Vec::new()));

    let storage = faulting(&estate.storage, &log);
    let corpus = open_two_held_models(&storage, &trace);
    corpus.ingest(TEXT_S, SOURCE_S, T_INGEST).expect("ingest old S");
    corpus.ingest(TEXT_T, SOURCE_T, T_INGEST).expect("ingest T");
    let old_covered = chunk_ids(&storage, SOURCE_S);
    let unaffected = chunk_ids(&storage, SOURCE_T);
    assert_eq!(held_vector_count(&corpus, &old_covered, MODEL_RI), old_covered.len(), "precondition: old S has RI vectors");
    assert_eq!(held_vector_count(&corpus, &old_covered, MODEL_LSA), old_covered.len(), "precondition: old S has LSA vectors");
    hold_erasure_of(&estate.storage, SOURCE_S, "s251-interrupted-high", T_EXPUNGE);

    corpus.ingest(TEXT_S, SOURCE_S, T_REINGEST).expect("re-add S after the erasure");
    let newer = texted_chunk_ids(&storage, SOURCE_S);
    assert_eq!(newer.len(), 1, "precondition: the re-add is one live, newer chunk");
    assert!(!old_covered.contains(&newer[0]), "precondition: the newer chunk has its own identity");
    assert_eq!(held_vector_count(&corpus, &newer, MODEL_RI), 1, "precondition: newer S has RI vectors");
    assert_eq!(held_vector_count(&corpus, &newer, MODEL_LSA), 1, "precondition: newer S has LSA vectors");
    hold_erasure_of(&estate.storage, SOURCE_S, "s251-interrupted-low", T_LOW_RECEIPT);
    assert_eq!(texted_chunk_ids(&storage, SOURCE_S), newer, "the lower receipt scrubs no newer S chunk");

    assert!(recall_ids(&corpus).iter().all(|id| !old_covered.contains(id)), "the held erasure hides old S before cleanup");
    log.arm("vectors");
    let interrupted = corpus.reconcile_erasure_derived_state();
    log.disarm();
    assert!(interrupted.is_err(), "the armed vector write fails the cleanup");
    assert!(log.faults() >= 1, "the fault landed on a vector write");
    let during = recall_ids(&corpus);
    assert!(during.iter().all(|id| !old_covered.contains(id)), "an interrupted cleanup keeps old S hidden");
    assert!(during.contains(&newer[0]), "newer S stays readable across the interrupted cleanup");

    corpus.reconcile_erasure_derived_state().expect("the retry completes the cleanup");
    assert_eq!(held_row_count_every_generation(&storage, &old_covered, MODEL_RI), 0, "the retry removes old S's RI vectors");
    assert_eq!(held_row_count_every_generation(&storage, &old_covered, MODEL_LSA), 0, "the retry removes old S's LSA vectors");
    assert_eq!(held_vector_count(&corpus, &newer, MODEL_RI), 1, "the retry keeps newer S's RI vector");
    assert_eq!(held_vector_count(&corpus, &newer, MODEL_LSA), 1, "the retry keeps newer S's LSA vector");
    assert_eq!(held_vector_count(&corpus, &unaffected, MODEL_RI), unaffected.len(), "T keeps its RI vectors");
    assert_eq!(held_vector_count(&corpus, &unaffected, MODEL_LSA), unaffected.len(), "T keeps its LSA vectors");
    let mut keyword: Vec<String> = corpus.bm25_top_k_by_source(QUERY, 10).expect("keyword recall").into_iter().map(|(source, _)| source).collect();
    keyword.sort();
    assert_eq!(keyword, vec![SOURCE_S.to_string(), SOURCE_T.to_string()], "BM25 keeps newer S and T after the retry");
    let after_retry = recall_ids(&corpus);
    assert!(after_retry.iter().all(|id| !old_covered.contains(id)), "the retry removes old S from the recall map");
    assert!(after_retry.contains(&newer[0]), "the retry keeps newer S in the recall map");

    corpus.ingest(TEXT_LIVE, SOURCE_U, T_LATER).expect("ingest a live source after the cleanup");
    let later = chunk_ids(&storage, SOURCE_U);
    assert_eq!(held_vector_count(&corpus, &later, MODEL_RI), later.len(), "the later live source is embedded");
    assert!(readable_sources(&corpus).contains(&SOURCE_U.to_string()), "the later live source is readable");

    drop(corpus);
    drop(storage);
    let estate = estate.reopen();
    let storage = faulting(&estate.storage, &log);
    let corpus = open_two_held_models(&storage, &trace);
    corpus.reconcile_erasure_derived_state().expect("a reopened retry succeeds");
    corpus.reconcile_erasure_derived_state().expect("a second reopened retry is idempotent");
    assert_eq!(held_row_count_every_generation(&storage, &old_covered, MODEL_RI), 0, "old S stays without RI vectors across the reopen");
    assert_eq!(held_row_count_every_generation(&storage, &old_covered, MODEL_LSA), 0, "old S stays without LSA vectors across the reopen");
    assert_eq!(held_vector_count(&corpus, &newer, MODEL_RI), 1, "newer S keeps its RI vector across the reopen");
    let reopened = recall_ids(&corpus);
    assert!(reopened.iter().all(|id| !old_covered.contains(id)), "old S stays hidden across the reopen");
    assert!(reopened.contains(&newer[0]), "newer S stays readable across the reopen");
    let readable = readable_sources(&corpus);
    assert!(readable.contains(&SOURCE_T.to_string()), "T stays readable across the reopen");
    assert!(readable.contains(&SOURCE_U.to_string()), "the later live source stays readable across the reopen");
}

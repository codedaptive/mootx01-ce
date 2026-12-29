use crate::claim_gate_stand_in::ClaimGateStandIn;
use crate::setup::rebuild_duty::{cross_bound, drop_by_mismatched_prior, fixture, stream, wait_for};
use corpus_kit::{Algorithm, AsideBuildOutcome, BM25Parameters, BM25RebuildOutcome, Corpus, CorpusContentEngine,
    EmbeddingModelConfig, InvertedIndexStore, KeywordIndexResidency, NonResidentReason};
use persistence_kit::{ResidentIndexBudget, ResidentMemoryLedger, SqliteStorage, Storage};
use queuekit::{HLC, Job, JobId, ObservationStatus, PersistenceKitBackend, QueueKit};
use std::sync::Arc;

#[test]
fn closed_gate_leaves_the_job_pending_after_cold_refusal() {
    let storage = crate::setup::storage();
    let ledger = Box::leak(Box::new(ResidentMemoryLedger::new(ResidentIndexBudget::Bytes(0), Some(10_000))));
    let store = InvertedIndexStore::open_with_resident_memory_ledger(&storage, ledger).unwrap();
    store.index("base", &["common".into(), "red".into()]).unwrap();
    let queue_storage = crate::setup::storage();
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).unwrap();
    let queue = Arc::new(QueueKit::new(PersistenceKitBackend::new(queue_storage)));
    let gate = Arc::new(ClaimGateStandIn::default());
    let duty = store.seam_start_rebuild_duty(queue.clone(), Some(gate));
    let hits = store.top_k(&["common".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["base"]);
    assert_eq!(ledger.refusal_count(), 1);
    wait_for(|| queue.pending_count_for_stream(&stream()).unwrap() == 1);
    ledger.configure(ResidentIndexBudget::Bytes(10_000), Some(10_000));
    let hits = store.top_k(&["common".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["base"]);
    assert!(store.inspect_resident(|resident| resident.is_none()));
    assert_eq!(ledger.reserved_bytes(), 0);
    assert_eq!(store.residency(), KeywordIndexResidency::NonResident(NonResidentReason::LedgerRefusal));
    assert_eq!(queue.pending_count_for_stream(&stream()).unwrap(), 1);
    duty.stop();
}

#[test]
fn stopping_one_handle_keeps_the_other_duty() {
    let scratch = crate::scratch::ScratchDir::new("bm25-two-duties");
    let storage = crate::sqlite_storage::sqlite(&scratch.file("estate.sqlite"));
    let gate = Arc::new(ClaimGateStandIn::default());
    let corpus = Arc::new(Corpus::open(storage.clone(), EmbeddingModelConfig::Deterministic)
        .unwrap().with_claim_gate(gate.clone()));
    let engine = Arc::new(CorpusContentEngine::standalone_on(storage.clone(), vec![EmbeddingModelConfig::Deterministic])
        .unwrap().with_claim_gate(gate.clone()));
    corpus.mount_ingest_queue().unwrap();
    engine.mount_ingest_queue().unwrap();
    let queue_storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(
        storage.configuration().queue_sibling("queue.sqlite").unwrap(),
    ).unwrap());
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).unwrap();
    let queue = QueueKit::new(PersistenceKitBackend::new(queue_storage));
    engine.drop_ingest_queue();
    let store = InvertedIndexStore::open_for_storage(&storage).unwrap();
    store.index("a", &["red".into()]).unwrap();
    store.top_k(&["red".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    drop_by_mismatched_prior(&store, &storage, "a");
    assert_eq!(store.residency(), KeywordIndexResidency::NonResident(NonResidentReason::DropAwaitingRebuild));
    wait_for(|| queue.pending_count_for_stream(&stream()).unwrap() == 1);
    assert_eq!(queue.in_flight_count_for_stream(&stream()).unwrap(), 0);
    gate.open();
    wait_for(|| store.residency() == KeywordIndexResidency::Resident);
    let hits = store.top_k(&["common".into()], 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["a"]);
    corpus.drop_ingest_queue();
}

#[test]
fn busy_pass_releases_the_job() {
    let (store, _ledger, queue, gate, _fresh, _storage) = fixture();
    let duty = store.seam_start_rebuild_duty(queue.clone(), Some(gate.clone()));
    cross_bound(&store);
    wait_for(|| queue.pending_count_for_stream(&stream()).unwrap() == 1);
    let (index, token) = match store.seam_build_aside(&mut || true).unwrap() {
        AsideBuildOutcome::Built(index, token) => (index, token),
        _ => panic!("first aside did not build"),
    };
    let outcome = store.seam_run_rebuild_duty(&mut || true).unwrap();
    assert_eq!(outcome, BM25RebuildOutcome::Busy);
    let before = gate.asks();
    gate.open();
    // Pass start, claim site, then next pass start; busy skips the build ask.
    wait_for(|| gate.asks() >= before + 3);
    gate.close();
    wait_for(|| queue.pending_count_for_stream(&stream()).unwrap() == 1);
    assert!(queue.completed(Some(&stream())).unwrap().is_empty());
    assert!(store.inspect_resident(|index| index.unwrap().seam_passes_rebuild_bound()));
    assert!(store.seam_catch_up_and_publish(index, token));
    duty.stop();
}

#[test]
fn stale_done_row_does_not_block_scheduling() {
    let (store, _ledger, queue, gate, _fresh, storage) = fixture();
    for (id, logical_count) in [("older-1", 0), ("older-2", 1), ("bm25-rebuild", 2)] {
        let stale = Job {
            id: JobId(id.into()), stream_id: stream(),
            submitted_at: HLC { physical_time: 0, logical_count, node_id: 0 },
            priority: 50, payload: Vec::new(), extensions: Default::default(),
        };
        queue.send(&stale).unwrap();
        assert_eq!(queue.drain_for_stream(&stream(), 1, 0.0).unwrap().len(), 1);
        queue.reply(&stale.id, ObservationStatus::Done, Vec::new()).unwrap();
    }
    assert_eq!(queue.completed(Some(&stream())).unwrap().len(), 3);
    let duty = store.seam_start_rebuild_duty(queue.clone(), Some(gate));
    drop_by_mismatched_prior(&store, &storage, "anchor");
    wait_for(|| queue.pending_count_for_stream(&stream()).unwrap() == 1);
    assert!(queue.completed(Some(&stream())).unwrap().is_empty());
    assert_eq!(store.residency(), KeywordIndexResidency::NonResident(NonResidentReason::DropAwaitingRebuild));
    duty.stop();
}

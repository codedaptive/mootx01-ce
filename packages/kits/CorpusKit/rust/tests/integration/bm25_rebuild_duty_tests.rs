#[path = "bm25_rebuild_duty_g2_tests.rs"]
mod g2_rework;

use crate::claim_gate_stand_in::ClaimGateStandIn;
use crate::setup::storage;
use crate::setup::rebuild_duty::{cross_bound, fixture, stream, wait_for};
use corpus_kit::{Algorithm, BM25Parameters, CorpusContentEngine, EmbeddingModelConfig,
    InvertedIndexStore, KeywordIndexResidency, NonResidentReason};
use persistence_kit::IsolationLevel;
use std::sync::Arc;
use std::time::Duration;

#[test]
fn past_bound_duty_swaps_to_fresh_ranking() {
    let (store, _ledger, queue, gate, fresh, _storage) = fixture();
    let duty = store.seam_start_rebuild_duty(queue.clone(), Some(gate.clone()));
    cross_bound(&store);
    assert!(store.inspect_resident(|index| index.unwrap().seam_passes_rebuild_bound()));
    wait_for(|| queue.pending_count_for_stream(&stream()).unwrap() == 1);
    gate.open();
    wait_for(|| !store.inspect_resident(|index| index.unwrap().seam_passes_rebuild_bound()));
    wait_for(|| queue.outstanding_count_for_stream(&stream()).unwrap() == 0);
    for terms in [vec!["red".into()], vec!["common".into(), "red".into()]] {
        assert_eq!(store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap(),
            fresh.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand));
    }
    duty.stop();
}

#[test]
fn closed_gate_leaves_the_job_pending() {
    let (store, ledger, queue, gate, _fresh, _storage) = fixture();
    let duty = store.seam_start_rebuild_duty(queue.clone(), Some(gate));
    cross_bound(&store);
    wait_for(|| queue.pending_count_for_stream(&stream()).unwrap() == 1);
    let charge = ledger.reserved_bytes();
    let resident_charge = store.inspect_resident(|index| index.unwrap().held_footprint());
    assert_eq!(charge, resident_charge);
    assert!(store.inspect_resident(|index| index.unwrap().seam_passes_rebuild_bound()));
    assert_eq!(queue.in_flight_count_for_stream(&stream()).unwrap(), 0);
    assert_eq!(queue.pending_count_for_stream(&stream()).unwrap(), 1);
    assert_eq!(ledger.reserved_bytes(), charge);
    duty.stop();
}

#[test]
fn held_build_answers_and_replays_before_swap() {
    let (store, _ledger, queue, gate, fresh, _storage) = fixture();
    let duty = store.seam_start_rebuild_duty(queue.clone(), Some(gate.clone()));
    cross_bound(&store);
    let terms = vec!["red".into()];
    let before = fresh.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand);
    wait_for(|| queue.pending_count_for_stream(&stream()).unwrap() == 1);
    gate.open_and_hold_build();
    gate.wait_held();
    let (sent, received) = std::sync::mpsc::channel();
    let query_store = store.clone();
    std::thread::spawn(move || {
        sent.send(query_store.top_k(&["red".into()], 10, BM25Parameters::default(), Algorithm::Wand)).unwrap();
    });
    let during = received.recv_timeout(Duration::from_secs(30));
    let writer_store = store.clone();
    let (started, ready) = std::sync::mpsc::channel();
    let writer = std::thread::spawn(move || {
        started.send(()).unwrap();
        writer_store.index("during", &["common".into(), "red".into()]).unwrap();
    });
    ready.recv().unwrap();
    gate.release(true);
    writer.join().unwrap();
    assert_eq!(during.unwrap().unwrap(), before);
    wait_for(|| queue.outstanding_count_for_stream(&stream()).unwrap() == 0);
    let expected = crate::setup::rebuild_duty::fresh(true);
    assert_eq!(store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap(),
        expected.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand));
    duty.stop();
}

#[test]
fn give_way_releases_and_next_pass_swaps() {
    let (store, ledger, queue, gate, fresh, _storage) = fixture();
    let duty = store.seam_start_rebuild_duty(queue.clone(), Some(gate.clone()));
    cross_bound(&store);
    wait_for(|| queue.pending_count_for_stream(&stream()).unwrap() == 1);
    let resident_charge = ledger.reserved_bytes();
    gate.open_and_hold_build();
    gate.wait_held();
    let during_charge = ledger.reserved_bytes();
    gate.release(false);
    assert!(during_charge > resident_charge);
    wait_for(|| queue.pending_count_for_stream(&stream()).unwrap() == 1);
    assert_eq!(ledger.reserved_bytes(), resident_charge);
    assert!(store.inspect_resident(|index| index.unwrap().seam_passes_rebuild_bound()));
    assert!(queue.completed(Some(&stream())).unwrap().is_empty());
    gate.open();
    wait_for(|| !store.inspect_resident(|index| index.unwrap().seam_passes_rebuild_bound()));
    wait_for(|| queue.outstanding_count_for_stream(&stream()).unwrap() == 0);
    let terms = vec!["red".into()];
    assert_eq!(store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap(),
        fresh.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand));
    duty.stop();
}

#[test]
fn mounted_duty_restores_a_drop_that_queries_cannot_rebuild() {
    let storage = storage();
    let store = InvertedIndexStore::open_for_storage(&storage).unwrap();
    let gate = Arc::new(ClaimGateStandIn::default());
    let engine = CorpusContentEngine::standalone_on(
        Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic],
    ).unwrap().with_claim_gate(gate.clone());
    store.index("a", &["blue".into()]).unwrap();
    let terms = vec!["blue".into()];
    store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    let engine = Arc::new(engine);
    engine.mount_ingest_queue().unwrap();
    store.begin_writes();
    let mut change = None;
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        change = Some(store.index_into("a", &["blue".into(), "green".into()], txn.row_store().as_ref())?);
        Ok(())
    }).unwrap();
    let mut change = change.unwrap();
    change.prior_terms = None;
    store.commit_writes(&[change]);
    let dropped = KeywordIndexResidency::NonResident(NonResidentReason::DropAwaitingRebuild);
    assert_eq!(engine.keyword_index_residency(), dropped);
    let hits = store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(hits.iter().map(|hit| hit.item_id.as_str()).collect::<Vec<_>>(), ["a"]);
    assert_eq!(engine.keyword_index_residency(), dropped);
    gate.wait_for_asks(1, Duration::from_secs(30));
    assert_eq!(engine.keyword_index_residency(), dropped);
    gate.open();
    let deadline = std::time::Instant::now() + Duration::from_secs(30);
    while engine.keyword_index_residency() != KeywordIndexResidency::Resident {
        let remaining = deadline.saturating_duration_since(std::time::Instant::now());
        assert!(!remaining.is_zero(), "rebuild duty did not restore the resident index");
        gate.wait_for_asks(gate.asks() + 1, remaining);
    }
    assert_eq!(store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap(), hits);
    engine.drop_ingest_queue();
}

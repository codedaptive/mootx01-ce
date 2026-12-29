use std::collections::BTreeSet;
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use corpus_kit::{Corpus, CorpusContentEngine, CorpusKitError, EmbeddingModelConfig};

use crate::drain_time::{put, upsert};
use crate::claim_gate_stand_in::ClaimGateStandIn;
use crate::setup::storage;
use crate::sqlite_storage::sqlite;

#[test]
fn a_closed_gate_worker_holds_no_lease_so_an_open_peer_drains() {
    let scratch = crate::scratch::ScratchDir::new("closed-gate-peer");
    let path = scratch.file("estate.sqlite");
    let storage_a = sqlite(&path);
    let storage_b = sqlite(&path);
    let probe = queuekit::DrainLease::new(std::path::Path::new(&path).parent().unwrap(), "encode", "probe-owner".into());
    let gate = Arc::new(ClaimGateStandIn::with_sampler(Box::new(move || {
        let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
        probe.is_held_by_other(now_secs)
    })));
    let engine_a = Arc::new(CorpusContentEngine::standalone_on(
        Arc::clone(&storage_a), vec![EmbeddingModelConfig::Deterministic],
    ).unwrap().with_claim_gate(gate.clone()));
    engine_a.mount_ingest_queue().unwrap();
    gate.wait_for_asks(3, Duration::from_secs(30));
    let samples = gate.samples();
    assert!(samples.len() >= 3);
    assert!(samples.iter().all(|held| !held), "the closed worker must ask before acquiring a lease");

    let engine_b = Arc::new(CorpusContentEngine::standalone_on(
        Arc::clone(&storage_b), vec![EmbeddingModelConfig::Deterministic],
    ).unwrap());
    let encoded = Arc::new((Mutex::new(BTreeSet::<String>::new()), Condvar::new()));
    let observed = Arc::clone(&encoded);
    engine_b.set_on_encoded(move |ids, _, _| {
        let (lock, changed) = &*observed;
        lock.lock().unwrap().extend(ids.iter().cloned());
        changed.notify_all();
    });
    engine_b.mount_ingest_queue().unwrap();
    let items = [("a", "apple harbour"), ("b", "birch meadow"), ("c", "cedar river")];
    let expected: BTreeSet<_> = items.iter().map(|(id, _)| id.to_string()).collect();
    let changes: Vec<_> = items.iter().map(|(id, text)| {
        put(&storage_b, id, text, 1_000);
        (upsert(id, text), 1_000)
    }).collect();
    engine_b.enqueue_change_batch(&changes).unwrap();
    let (lock, changed) = &*encoded;
    let seen = {
        let (seen, _) = changed.wait_timeout_while(
            lock.lock().unwrap(), Duration::from_secs(30), |seen| !expected.is_subset(seen),
        ).unwrap();
        seen.clone()
    };
    engine_a.drop_ingest_queue();
    engine_b.drop_ingest_queue();
    assert_eq!(seen, expected, "the open peer must encode every enqueued id");
}

#[test]
fn a_holder_releases_the_lease_when_its_gate_closes() {
    let scratch = crate::scratch::ScratchDir::new("closing-gate-peer");
    let path = scratch.file("estate.sqlite");
    let storage_a = sqlite(&path);
    let storage_b = sqlite(&path);
    let probe = queuekit::DrainLease::new(std::path::Path::new(&path).parent().unwrap(), "encode", "probe-owner".into());
    let gate = Arc::new(ClaimGateStandIn::with_sampler(Box::new(move || {
        let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
        probe.is_held_by_other(now_secs)
    })));
    gate.open();
    let engine_a = Arc::new(CorpusContentEngine::standalone_on(
        Arc::clone(&storage_a), vec![EmbeddingModelConfig::Deterministic],
    ).unwrap().with_claim_gate(gate.clone()));
    let encoded_a = Arc::new((Mutex::new(BTreeSet::<String>::new()), Condvar::new()));
    let observed_a = Arc::clone(&encoded_a);
    let closing_gate = gate.clone();
    let worker_at_close = Arc::new(Mutex::new(None::<u64>));
    let closed_at = Arc::clone(&worker_at_close);
    engine_a.set_on_encoded(move |ids, _, _| {
        closed_at.lock().unwrap().get_or_insert_with(|| closing_gate.close_for_worker());
        let (lock, changed) = &*observed_a;
        lock.lock().unwrap().extend(ids.iter().cloned());
        changed.notify_all();
    });
    engine_a.mount_ingest_queue().unwrap();
    put(&storage_a, "first", "apple harbour", 1_000);
    engine_a.enqueue_change_batch(&[(upsert("first", "apple harbour"), 1_000)]).unwrap();
    let (lock, changed) = &*encoded_a;
    let (seen, _) = changed.wait_timeout_while(
        lock.lock().unwrap(), Duration::from_secs(30), |seen| !seen.contains("first"),
    ).unwrap();
    assert!(seen.contains("first"), "the first worker must encode its first item");
    drop(seen);
    let worker_at_close = worker_at_close.lock().unwrap().unwrap();
    gate.wait_for_worker_asks(worker_at_close + 3, Duration::from_secs(30));
    // The gate closes in on_encoded on the worker thread, so the worker's next three asks are fixed: the
    // settle ask is refused with the lease still held, the first refused top-of-loop pass is sampled held
    // and then releases, and the ask after it is sampled free. The BM25 duty's asks are not counted.
    let n = usize::try_from(worker_at_close).unwrap();
    assert_eq!(gate.worker_samples()[n..n + 3], [true, true, false], "the first refused pass must release the lease");
    let probe = queuekit::DrainLease::new(std::path::Path::new(&path).parent().unwrap(), "encode", "probe-owner".into());
    let now_secs = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs_f64();
    assert!(!probe.is_held_by_other(now_secs));

    let engine_b = Arc::new(CorpusContentEngine::standalone_on(
        Arc::clone(&storage_b), vec![EmbeddingModelConfig::Deterministic],
    ).unwrap());
    let encoded_b = Arc::new((Mutex::new(BTreeSet::<String>::new()), Condvar::new()));
    let observed_b = Arc::clone(&encoded_b);
    engine_b.set_on_encoded(move |ids, _, _| {
        let (lock, changed) = &*observed_b;
        lock.lock().unwrap().extend(ids.iter().cloned());
        changed.notify_all();
    });
    engine_b.mount_ingest_queue().unwrap();
    let items = [("b", "birch meadow"), ("c", "cedar river"), ("d", "dune coast")];
    let expected: BTreeSet<_> = items.iter().map(|(id, _)| id.to_string()).collect();
    let changes: Vec<_> = items.iter().map(|(id, text)| {
        put(&storage_b, id, text, 1_000);
        (upsert(id, text), 1_000)
    }).collect();
    engine_b.enqueue_change_batch(&changes).unwrap();
    let (lock, changed) = &*encoded_b;
    let seen_b = {
        let (seen, _) = changed.wait_timeout_while(
            lock.lock().unwrap(), Duration::from_secs(30), |seen| !expected.is_subset(seen),
        ).unwrap();
        seen.clone()
    };
    engine_a.drop_ingest_queue();
    engine_b.drop_ingest_queue();
    assert_eq!(seen_b, expected, "the open peer must encode every id");
    assert_eq!(*encoded_a.0.lock().unwrap(), BTreeSet::from(["first".to_string()]));
}

#[test]
fn a_barrier_waits_while_the_gate_is_closed() {
    let storage = storage();
    let gate = Arc::new(ClaimGateStandIn::default());
    let engine = Arc::new(CorpusContentEngine::standalone_on(
        Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic],
    ).unwrap().with_claim_gate(gate.clone()));
    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let recorded = Arc::clone(&calls);
    engine.set_on_encoded(move |ids, _, _| recorded.lock().unwrap().extend_from_slice(ids));
    engine.mount_ingest_queue().unwrap();
    let items = [("a", "apple harbour"), ("b", "birch meadow"), ("c", "cedar river")];
    let changes: Vec<_> = items.iter().map(|(id, text)| {
        put(&storage, id, text, 1_000);
        (upsert(id, text), 1_000)
    }).collect();
    engine.enqueue_change_batch(&changes).unwrap();
    gate.wait_for_asks(1, Duration::from_secs(30));
    assert_eq!(engine.await_ingest_drain_within(Duration::from_secs(1)),
        Err(CorpusKitError::DrainTimeout { pending: 3, in_flight: 0 }));
    assert_eq!(engine.ingest_queue_depth().unwrap(), (3, 0));
    assert!(calls.lock().unwrap().is_empty());
    engine.drop_ingest_queue();
}

#[test]
fn closed_gate_holds_the_content_drain_and_open_gate_resumes_it() {
    let storage = storage();
    let gate = Arc::new(ClaimGateStandIn::default());
    let engine = Arc::new(CorpusContentEngine::standalone_on(
        Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic],
    ).unwrap().with_claim_gate(gate.clone()));
    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let recorded = Arc::clone(&calls);
    engine.set_on_encoded(move |ids, _, _| recorded.lock().unwrap().extend_from_slice(ids));
    engine.mount_ingest_queue().unwrap();
    let items = [("a", "apple harbour"), ("b", "birch meadow"), ("c", "cedar river")];
    let changes: Vec<_> = items.iter().map(|(id, text)| {
        put(&storage, id, text, 1_000);
        (upsert(id, text), 1_000)
    }).collect();
    engine.enqueue_change_batch(&changes).unwrap();
    gate.wait_for_asks(gate.asks() + 3, Duration::from_secs(30));
    assert_eq!(engine.ingest_queue_depth().unwrap(), (items.len(), 0));
    assert!(calls.lock().unwrap().is_empty());
    assert!(engine.recall("harbour", 10).unwrap().is_empty());
    gate.open();
    gate.wait_until_drained(|| engine.ingest_queue_depth().unwrap());
    let seen: BTreeSet<_> = calls.lock().unwrap().iter().cloned().collect();
    assert_eq!(seen, items.iter().map(|(id, _)| id.to_string()).collect());
    for (id, text) in items {
        assert!(engine.recall(text, 10).unwrap().iter().any(|hit| hit.id == id && hit.keyword_score.is_some()));
    }
    engine.drop_ingest_queue();
}

#[test]
fn closed_gate_holds_the_corpus_encode_drain_and_open_gate_resumes_it() {
    let gate = Arc::new(ClaimGateStandIn::default());
    let corpus = Arc::new(Corpus::open(storage(), EmbeddingModelConfig::Deterministic)
        .unwrap().with_claim_gate(gate.clone()));
    let calls = Arc::new(Mutex::new(Vec::<String>::new()));
    let recorded = Arc::clone(&calls);
    corpus.set_on_encoded(move |ids, _| recorded.lock().unwrap().extend_from_slice(ids));
    corpus.mount_ingest_queue().unwrap();
    let items = [("apple harbour", "a"), ("birch meadow", "b"), ("cedar river", "c")];
    for (text, id) in items {
        corpus.enqueue_ingest(text, id, 1_000).unwrap();
    }
    gate.wait_for_asks(gate.asks() + 3, Duration::from_secs(30));
    assert_eq!(corpus.ingest_queue_depth().unwrap(), (items.len(), 0));
    assert_eq!(corpus.count().unwrap(), 0);
    assert!(calls.lock().unwrap().is_empty());
    gate.open();
    gate.wait_until_drained(|| corpus.ingest_queue_depth().unwrap());
    let seen: BTreeSet<_> = calls.lock().unwrap().iter().cloned().collect();
    assert_eq!(seen, items.iter().map(|(_, id)| id.to_string()).collect());
    assert_eq!(corpus.count().unwrap(), items.len());
    corpus.drop_ingest_queue();
}

#[test]
fn an_explicit_drain_claims_while_the_gate_is_closed() {
    let items = [("a", "apple harbour"), ("b", "birch meadow"), ("c", "cedar river")];
    let expected = items.iter().map(|(id, _)| id.to_string()).collect();
    let gate = Arc::new(ClaimGateStandIn::default());
    let corpus = Arc::new(Corpus::open(storage(), EmbeddingModelConfig::Deterministic)
        .unwrap().with_claim_gate(gate.clone()));
    corpus.mount_ingest_queue().unwrap();
    for (id, text) in items {
        corpus.enqueue_ingest(text, id, 1_000).unwrap();
    }
    gate.wait_for_asks(1, Duration::from_secs(30));
    assert_eq!(corpus.drain_ingest_queue_once().unwrap(), 3);
    assert_eq!(corpus.indexed_source_ids().unwrap(), expected);
    assert_eq!(corpus.ingest_queue_depth().unwrap(), (0, 0));
    corpus.drop_ingest_queue();

    let storage = storage();
    let gate = Arc::new(ClaimGateStandIn::default());
    let engine = Arc::new(CorpusContentEngine::standalone_on(
        Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic],
    ).unwrap().with_claim_gate(gate.clone()));
    let encoded = Arc::new(Mutex::new(BTreeSet::<String>::new()));
    let observed = Arc::clone(&encoded);
    engine.set_on_encoded(move |ids, _, _| observed.lock().unwrap().extend(ids.iter().cloned()));
    engine.mount_ingest_queue().unwrap();
    let changes: Vec<_> = items.iter().map(|(id, text)| {
        put(&storage, id, text, 1_000);
        (upsert(id, text), 1_000)
    }).collect();
    engine.enqueue_change_batch(&changes).unwrap();
    gate.wait_for_asks(1, Duration::from_secs(30));
    assert_eq!(engine.drain_content_queue_once().unwrap(), 3);
    assert_eq!(engine.indexed_source_ids().unwrap(), expected);
    assert_eq!(*encoded.lock().unwrap(), items.iter().map(|(id, _)| id.to_string()).collect());
    assert_eq!(engine.ingest_queue_depth().unwrap(), (0, 0));
    engine.drop_ingest_queue();
}

#[test]
fn closed_gate_holds_the_corpus_import_drain_and_open_gate_resumes_it() {
    let gate = Arc::new(ClaimGateStandIn::default());
    let corpus = Arc::new(Corpus::open(storage(), EmbeddingModelConfig::Deterministic)
        .unwrap().with_claim_gate(gate.clone()));
    corpus.mount_ingest_queue().unwrap();
    let items = [
        ("apple harbour".into(), "a".into(), 1_000),
        ("birch meadow".into(), "b".into(), 1_000),
        ("cedar river".into(), "c".into(), 1_000),
    ];
    corpus.enqueue_ingest_batch_import(&items).unwrap();
    gate.wait_for_asks(gate.asks() + 3, Duration::from_secs(30));
    assert_eq!(corpus.import_queue_depth().unwrap(), (items.len(), 0));
    assert_eq!(corpus.count().unwrap(), 0);
    gate.open();
    gate.wait_until_drained(|| corpus.import_queue_depth().unwrap());
    assert_eq!(corpus.count().unwrap(), items.len());
    corpus.drop_ingest_queue();
}

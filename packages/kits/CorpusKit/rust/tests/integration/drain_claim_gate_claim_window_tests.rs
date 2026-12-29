use std::sync::{Arc, Mutex};
use std::time::Instant;

use corpus_kit::{Corpus, CorpusContentEngine, DrainClaimSite, EmbeddingModelConfig,
    with_drain_claim_window_on_this_thread};

use crate::claim_window::{held, probe, Window, TIMEOUT};
use crate::drain_time::{put, upsert};
use crate::setup::rebuild_duty::{cross_bound, fixture, stream};
use crate::sqlite_storage::sqlite;

#[test]
fn content_drain_rechecks_the_gate_in_the_claim_window() {
    let scratch = crate::scratch::ScratchDir::new("content-claim-window");
    let path = scratch.file("estate.sqlite");
    let storage = sqlite(&path);
    let window = Arc::new(Window::default());
    let gate = window.gate();
    let engine = Arc::new(CorpusContentEngine::standalone_on(
        Arc::clone(&storage), vec![EmbeddingModelConfig::Deterministic],
    ).unwrap().with_claim_gate(gate.clone()));
    let encoded = Arc::new(Mutex::new(Vec::<String>::new()));
    let calls = encoded.clone();
    engine.set_on_encoded(move |ids, _, _| calls.lock().unwrap().extend_from_slice(ids));
    with_drain_claim_window_on_this_thread(window.hook(&gate, DrainClaimSite::ContentDrain), || {
        engine.mount_ingest_queue().unwrap();
    });
    let changes: Vec<_> = [("a", "apple harbour"), ("b", "birch meadow"), ("c", "cedar river")]
        .iter().map(|(id, text)| { put(&storage, id, text, 1_000); (upsert(id, text), 1_000) }).collect();
    engine.enqueue_change_batch(&changes).unwrap();
    let weak = Arc::downgrade(&engine);
    let lease = probe(&path, "encode");
    window.observe(Box::new(move || (weak.upgrade().unwrap().ingest_queue_depth().unwrap(), held(&lease))));
    gate.open();
    let (fired, samples) = window.wait(true, 1);
    let depth = engine.ingest_queue_depth().unwrap();
    let seen = encoded.lock().unwrap().clone();
    engine.drop_ingest_queue();
    assert!(fired, "content claim window did not fire");
    assert_eq!(samples.first().map(|s| s.0), Some((3, 0)), "first ask must precede the claim");
    assert_eq!(samples.first().map(|s| s.1), Some(true), "the worker must hold the lease at the claim window");
    assert_eq!(samples.last().map(|s| s.1), Some(false), "refusal must release the encode lease");
    assert_eq!(depth, (3, 0));
    assert!(seen.is_empty());
}

#[test]
fn corpus_encode_rechecks_the_gate_in_the_claim_window() {
    let scratch = crate::scratch::ScratchDir::new("encode-claim-window");
    let path = scratch.file("estate.sqlite");
    let window = Arc::new(Window::default());
    let gate = window.gate();
    let corpus = Arc::new(Corpus::open(sqlite(&path), EmbeddingModelConfig::Deterministic)
        .unwrap().with_claim_gate(gate.clone()));
    let encoded = Arc::new(Mutex::new(Vec::<String>::new()));
    let calls = encoded.clone();
    corpus.set_on_encoded(move |ids, _| calls.lock().unwrap().extend_from_slice(ids));
    with_drain_claim_window_on_this_thread(window.hook(&gate, DrainClaimSite::CorpusEncode), || {
        corpus.mount_ingest_queue().unwrap();
    });
    for (text, id) in [("apple harbour", "a"), ("birch meadow", "b"), ("cedar river", "c")] {
        corpus.enqueue_ingest(text, id, 1_000).unwrap();
    }
    let weak = Arc::downgrade(&corpus);
    let lease = probe(&path, "encode");
    window.observe(Box::new(move || (weak.upgrade().unwrap().ingest_queue_depth().unwrap(), held(&lease))));
    gate.open();
    let (fired, samples) = window.wait(true, 1);
    let depth = corpus.ingest_queue_depth().unwrap();
    let count = corpus.count().unwrap();
    let seen = encoded.lock().unwrap().clone();
    corpus.drop_ingest_queue();
    assert!(fired, "encode claim window did not fire");
    assert_eq!(samples.first().map(|s| s.0), Some((3, 0)), "first ask must precede the claim");
    assert_eq!(samples.first().map(|s| s.1), Some(true), "the worker must hold the lease at the claim window");
    assert_eq!(samples.last().map(|s| s.1), Some(false), "refusal must release the encode lease");
    assert_eq!(depth, (3, 0));
    assert_eq!(count, 0);
    assert!(seen.is_empty());
}

#[test]
fn corpus_import_rechecks_the_gate_in_the_claim_window() {
    let scratch = crate::scratch::ScratchDir::new("import-claim-window");
    let path = scratch.file("estate.sqlite");
    let window = Arc::new(Window::default());
    let gate = window.gate();
    let corpus = Arc::new(Corpus::open(sqlite(&path), EmbeddingModelConfig::Deterministic)
        .unwrap().with_claim_gate(gate.clone()));
    with_drain_claim_window_on_this_thread(window.hook(&gate, DrainClaimSite::CorpusImport), || {
        corpus.mount_ingest_queue().unwrap();
    });
    corpus.enqueue_ingest_batch_import(&[
        ("apple harbour".into(), "a".into(), 1_000),
        ("birch meadow".into(), "b".into(), 1_000),
        ("cedar river".into(), "c".into(), 1_000),
    ]).unwrap();
    let weak = Arc::downgrade(&corpus);
    let lease = probe(&path, "import");
    window.observe(Box::new(move || (weak.upgrade().unwrap().import_queue_depth().unwrap(), held(&lease))));
    gate.open();
    let (fired, samples) = window.wait(true, 1);
    let depth = corpus.import_queue_depth().unwrap();
    let count = corpus.count().unwrap();
    corpus.drop_ingest_queue();
    assert!(fired, "import claim window did not fire");
    assert_eq!(samples.first().map(|s| s.0), Some((3, 0)), "first ask must precede the claim");
    assert_eq!(samples.first().map(|s| s.1), Some(true), "the worker must hold the lease at the claim window");
    assert_eq!(samples.last().map(|s| s.1), Some(false), "refusal must release the import lease");
    assert_eq!(depth, (3, 0));
    assert_eq!(count, 0);
}

#[test]
fn bm25_rebuild_rechecks_the_gate_in_the_claim_window() {
    let (store, _ledger, queue, _fixture_gate, _fresh, _storage) = fixture();
    let window = Arc::new(Window::default());
    let gate = window.gate();
    let duty = with_drain_claim_window_on_this_thread(window.hook(&gate, DrainClaimSite::Bm25Rebuild), || {
        store.seam_start_rebuild_duty(queue.clone(), Some(gate.clone()))
    });
    cross_bound(&store);
    let deadline = Instant::now() + TIMEOUT;
    while queue.pending_count_for_stream(&stream()).unwrap() != 1 {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            duty.stop();
            panic!("rebuild job was not enqueued");
        }
        gate.wait_for_asks(gate.asks() + 1, remaining);
    }
    let sampled_queue = queue.clone();
    window.observe(Box::new(move || ((
        sampled_queue.pending_count_for_stream(&stream()).unwrap(),
        sampled_queue.in_flight_count_for_stream(&stream()).unwrap(),
    ), false)));
    gate.open();
    let (fired, _) = window.wait(false, 2);
    let depth = (queue.pending_count_for_stream(&stream()).unwrap(),
        queue.in_flight_count_for_stream(&stream()).unwrap());
    duty.stop();
    let samples = window.samples();
    assert!(fired, "rebuild claim window did not fire");
    assert!(samples.len() >= 2, "expected at least two worker asks");
    assert_eq!(samples.first().map(|s| s.0), Some((1, 0)), "first ask must precede the claim");
    assert!(samples.iter().all(|s| s.0 == (1, 0)), "a refused claim must stay refused at every later ask");
    assert_eq!(depth, (1, 0));
}

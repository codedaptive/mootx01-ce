use std::sync::{Arc, Mutex, mpsc};
use std::sync::atomic::{AtomicBool, Ordering};

use corpus_kit::{BasisStore, CorpusContentStore, CorpusDocumentStore};
use super::setup::{Fixture, MODEL, NOW};

#[test]
fn train_waits_for_settle_gate() {
    let fixture = Fixture::new();
    let store = BasisStore::new(Arc::clone(&fixture.storage));
    let documents = CorpusDocumentStore::new(Arc::clone(&fixture.storage));
    assert_eq!(store.trained_chunk_count(MODEL, "1.1.0").unwrap(), Some(3));
    documents.put("harbour lantern galaxy telescope stars", "d", NOW + 1).unwrap();

    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let (observed_tx, observed_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    let first = AtomicBool::new(true);
    let hook_store = BasisStore::new(Arc::clone(&fixture.storage));
    fixture.engine.set_before_reindex_publish(Some(Box::new(move || {
        if first.swap(false, Ordering::AcqRel) {
            entered_tx.send(()).unwrap();
            release_rx.lock().unwrap().recv().unwrap();
            observed_tx.send(hook_store.trained_chunk_count(MODEL, "1.1.0").unwrap().unwrap()).unwrap();
        }
    })));

    std::thread::scope(|scope| {
        let settle = scope.spawn(|| fixture.engine.index_content("d", NOW + 2));
        let entered = loop {
            if entered_rx.try_recv().is_ok() { break true; }
            if settle.is_finished() { break false; }
            std::thread::yield_now();
        };
        assert!(entered, "indexing must reach the settle's publish hook");
        // Unindexed source documents make the forced train rebuild from the
        // corpus and take the basis past the stability threshold.
        for i in 0..50 {
            documents.put(&format!("orchard river forest unique{i}"), &format!("extra-{i}"), NOW + 3).unwrap();
        }
        let train = scope.spawn(|| fixture.engine.train_trainable_slots(NOW + 4, true));
        let waiting = loop {
            if fixture.engine.reindex_pass_waiters() > 0 { break true; }
            if train.is_finished() { break false; }
            std::thread::yield_now();
        };
        release_tx.send(()).unwrap();
        let during = observed_rx.recv().unwrap();
        let settled = settle.join().unwrap();
        let trained = train.join().unwrap();
        assert!(waiting, "direct train must wait for the settle's gate");
        assert_eq!(during, 3, "basis must remain young while settle holds the gate: {during}");
        assert!(settled.is_ok(), "settle must succeed: {settled:?}");
        let digests = trained.expect("direct train must succeed after the settle");
        assert!(digests.contains_key(MODEL), "forced train must return the model digest");
        assert_eq!(store.trained_chunk_count(MODEL, "1.1.0").unwrap(), Some(54));
        // The settle publishes G2; direct training publishes a basis, not a vector generation.
        assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), 2);
    });
}

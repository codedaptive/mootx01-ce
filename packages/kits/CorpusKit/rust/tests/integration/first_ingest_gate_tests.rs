use std::sync::{Arc, Mutex, mpsc};
use std::sync::atomic::{AtomicBool, Ordering};

use corpus_kit::{BasisStore, CorpusContentStore, CorpusDocumentStore};
use super::setup::{Fixture, MODEL, NOW};
use super::setup::{open_both, LSA, VERSION};

#[test]
fn first_ingest_waits_for_held_pass() {
    let fixture = Fixture::new();
    let store = BasisStore::new(Arc::clone(&fixture.storage));
    let documents = CorpusDocumentStore::new(Arc::clone(&fixture.storage));
    documents.put("copper orchard blossoms garden meadow sunshine petals birds", "grown", NOW + 1).unwrap();
    assert!(fixture.engine.index_content_structural("grown", NOW + 2).unwrap());
    let engine = open_both(&fixture.storage);
    documents.put("silver orchard blossoms garden meadow sunshine petals birds", "new", NOW + 3).unwrap();
    assert_eq!(store.trained_chunk_count(MODEL, VERSION).unwrap(), Some(3));
    assert_eq!(store.trained_chunk_count(LSA, VERSION).unwrap(), None);
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    let first = AtomicBool::new(true);
    engine.set_before_reindex_publish(Some(Box::new(move || {
        if first.swap(false, Ordering::AcqRel) {
            entered_tx.send(()).unwrap();
            release_rx.lock().unwrap().recv().unwrap();
        }
    })));

    std::thread::scope(|scope| {
        let settle = scope.spawn(|| engine.index_content("a", NOW + 4));
        let entered = loop {
            if entered_rx.try_recv().is_ok() { break true; }
            if settle.is_finished() { break false; }
            std::thread::yield_now();
        };
        if !entered {
            settle.join().unwrap().unwrap();
            panic!("settle must reach its publish hook");
        }
        let ingest = scope.spawn(|| engine.index_content("new", NOW + 5));
        let waiting = loop {
            if engine.reindex_pass_waiters() == 1 { break true; }
            if ingest.is_finished() || store.trained_chunk_count(LSA, VERSION).unwrap().is_some() { break false; }
            std::thread::yield_now();
        };
        let during = store.trained_chunk_count(LSA, VERSION).unwrap();
        let finished_before_release = ingest.is_finished();
        release_tx.send(()).unwrap();
        let settle_result = settle.join().unwrap();
        let ingest_result = ingest.join().unwrap();
        assert!(waiting, "first ingest must wait for the settle gate");
        assert!(!finished_before_release, "first ingest must not finish before release");
        assert_eq!(during, None, "the untrained slot must remain untrained while settle holds the gate");
        assert_eq!(settle_result.unwrap(), true);
        assert_eq!(ingest_result.unwrap(), true);
        assert!(store.trained_chunk_count(LSA, VERSION).unwrap().is_some(), "ingest must train the untrained slot");
    });
}

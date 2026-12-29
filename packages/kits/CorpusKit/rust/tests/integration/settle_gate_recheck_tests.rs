use std::sync::{Arc, Mutex, mpsc};
use std::sync::atomic::{AtomicBool, Ordering};

use corpus_kit::{BasisStore, CorpusContentStore, CorpusDocumentStore};
use super::setup::{Fixture, basis, MODEL, NOW};

#[test]
fn settle_rechecks_stability_after_gate() {
    let fixture = Fixture::new();
    let store = BasisStore::new(Arc::clone(&fixture.storage));
    let initial = store.load(MODEL, "1.1.0").unwrap().unwrap();
    let documents = CorpusDocumentStore::new(Arc::clone(&fixture.storage));
    documents.put("harbour lantern galaxy telescope stars", "d", NOW + 1).unwrap();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    let first = AtomicBool::new(true);
    fixture.engine.set_before_settle_gate(Some(Arc::new(move || {
        if first.swap(false, Ordering::AcqRel) {
            entered_tx.send(()).unwrap();
            release_rx.lock().unwrap().recv().unwrap();
        }
    })));

    std::thread::scope(|scope| {
        let indexed = scope.spawn(|| fixture.engine.index_content("d", NOW + 2));
        let entered = loop {
            if entered_rx.try_recv().is_ok() { break true; }
            if indexed.is_finished() { break false; }
            std::thread::yield_now();
        };
        let published = entered.then(|| {
            for i in 0..50 {
                documents.put(&format!("orchard river forest unique{i}"), &format!("extra-{i}"), NOW + 3).unwrap();
            }
            fixture.engine.reindex(NOW + 4).unwrap();
            (fixture.vectors.serving_generation(MODEL).unwrap(),
             store.load(MODEL, "1.1.0").unwrap().unwrap(), basis(&fixture.storage))
        });
        release_tx.send(()).unwrap();
        let result = indexed.join().unwrap();
        assert_eq!(initial.trained_chunk_count, 3);
        assert!(entered, "indexing must enter the settle gate hook");
        assert!(result.is_ok(), "indexing must succeed: {result:?}");
        let (generation, stable, stable_basis) = published.unwrap();
        assert_eq!(generation, 2);
        assert!(stable.trained_chunk_count >= 50);
        assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), generation,
            "settle must not publish another generation after the basis became stable");
        assert_eq!(basis(&fixture.storage), stable_basis);
        let after = store.load(MODEL, "1.1.0").unwrap().unwrap();
        assert_eq!(after, stable);
    });
}

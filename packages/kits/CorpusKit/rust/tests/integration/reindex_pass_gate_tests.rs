use std::sync::{Arc, Mutex, mpsc};
use std::sync::atomic::{AtomicBool, Ordering};

use corpus_kit::{BasisStore, CorpusContentStore, CorpusDocumentStore, RetrainingBudget, RetrainingPhase};
use super::setup::{Fixture, MODEL, NOW};

#[test]
fn settle_skips_while_reindex_pass_held() {
    let fixture = Fixture::new();
    let store = BasisStore::new(Arc::clone(&fixture.storage));
    let before = store.load(MODEL, "1.1.0").unwrap().unwrap();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    let first_progress = AtomicBool::new(true);
    let index_finished = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let pass = scope.spawn(|| fixture.engine.reindex_with_budget_reporting(
            NOW + 2, &RetrainingBudget::unbounded(), &|progress| {
                // Held at the Training progress report, not the before-publish hook: that hook runs
                // under a mutex (src/content_engine/reindex_publish_seams.rs:16-18), so a gate-less second pass
                // would block there and the test would hang instead of failing.
                if progress.phase == RetrainingPhase::Training && first_progress.swap(false, Ordering::AcqRel) {
                    entered_tx.send(()).unwrap();
                    release_rx.lock().unwrap().recv().unwrap();
                }
            }));
        let entered = loop {
            if entered_rx.try_recv().is_ok() { break true; }
            if pass.is_finished() { break false; }
            std::thread::yield_now();
        };
        CorpusDocumentStore::new(Arc::clone(&fixture.storage))
            .put("harbour ferry lantern galaxy planet astronomy telescope stars", "d", NOW + 1).unwrap();
        let tries_before = fixture.engine.reindex_pass_tries();
        let indexed = scope.spawn(|| {
            let result = fixture.engine.index_content("d", NOW + 3);
            index_finished.store(true, Ordering::Release);
            result
        });
        while !index_finished.load(Ordering::Acquire)
            && fixture.engine.reindex_pass_waiters() == 0
            && fixture.engine.reindex_pass_tries() <= tries_before
            && !indexed.is_finished() {
            std::thread::yield_now();
        }
        let waiters_at_exit = fixture.engine.reindex_pass_waiters();
        let during = store.load(MODEL, "1.1.0").unwrap().unwrap();
        let during_trained = during.trained_chunk_count;
        let during_count = fixture.engine.count().unwrap();
        release_tx.send(()).unwrap();
        let result = pass.join().unwrap();
        let indexed = indexed.join().unwrap();
        assert_eq!(before.trained_chunk_count, 3);
        assert!(before.trained_chunk_count < 50);
        assert!(entered, "first pass must enter its training progress callback");
        assert!(fixture.engine.reindex_pass_tries() > tries_before, "settle must reach the gate");
        assert_eq!(waiters_at_exit, 0);
        assert!(indexed.is_ok(), "indexing while the pass is held: {indexed:?}");
        assert_eq!(during, before);
        assert_eq!(during_count, 4);
        assert!(during_trained < during_count, "growth remains owed during the pass");
        let report = result.expect("held reindex must publish");
        assert!(report.completed_model_ids.iter().any(|id| id == MODEL));
    });
    assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), fixture.generation + 1);
    let trained = store.trained_chunk_count(MODEL, "1.1.0").unwrap().unwrap();
    assert_eq!(trained, 3, "the held reindex admitted three documents before the fourth was added");
    assert_eq!(fixture.engine.count().unwrap(), 4);
    assert!(trained < fixture.engine.count().unwrap(), "growth remains owed after publish");
    fixture.engine.index_content("d", NOW + 4).unwrap();
    assert_eq!(store.trained_chunk_count(MODEL, "1.1.0").unwrap().unwrap(), 4);
    assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), fixture.generation + 2);
}

#[test]
fn reindex_waits_for_held_pass() {
    let fixture = Fixture::new();
    let order = Arc::new(Mutex::new(Vec::new()));
    let pass1_thread = Arc::new(Mutex::new(None));
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    let first_progress = AtomicBool::new(true);
    let hook_order = Arc::clone(&order);
    let hook_pass1_thread = Arc::clone(&pass1_thread);
    fixture.engine.set_before_reindex_publish(Some(Box::new(move || {
        if Some(std::thread::current().id()) != *hook_pass1_thread.lock().unwrap() {
            hook_order.lock().unwrap().push("pass2 publish hook");
        }
    })));
    std::thread::scope(|scope| {
        let pass1 = scope.spawn(|| {
            *pass1_thread.lock().unwrap() = Some(std::thread::current().id());
            fixture.engine.reindex_with_budget_reporting(
                NOW + 2, &RetrainingBudget::unbounded(), &|progress| {
                    // Held at the Training progress report, not the before-publish hook: that hook runs
                    // under a mutex (src/content_engine/reindex_publish_seams.rs:16-18), so a gate-less second pass
                    // would block there and the test would hang instead of failing.
                    if progress.phase == RetrainingPhase::Training && first_progress.swap(false, Ordering::AcqRel) {
                        order.lock().unwrap().push("pass1 hold");
                        entered_tx.send(()).unwrap();
                        release_rx.lock().unwrap().recv().unwrap();
                    }
                })
        });
        let entered = loop {
            if entered_rx.try_recv().is_ok() { break true; }
            if pass1.is_finished() { break false; }
            std::thread::yield_now();
        };
        let pass2 = scope.spawn(|| fixture.engine.reindex(NOW + 3));
        loop {
            if fixture.engine.reindex_pass_waiters() != 0
                || order.lock().unwrap().contains(&"pass2 publish hook")
                || pass2.is_finished() { break; }
            std::thread::yield_now();
        }
        let waiters = fixture.engine.reindex_pass_waiters();
        let before_release = order.lock().unwrap().clone();
        order.lock().unwrap().push("release pass1");
        release_tx.send(()).unwrap();
        let result1 = pass1.join().unwrap();
        let result2 = pass2.join().unwrap();
        assert_eq!(fixture.engine.reindex_pass_waiters(), 0);
        assert!(entered, "first pass must enter its training progress callback");
        assert_eq!(waiters, 1);
        assert_eq!(before_release, ["pass1 hold"]);
        let report = result1.expect("first reindex must publish");
        assert!(report.completed_model_ids.iter().any(|id| id == MODEL));
        assert!(result2.is_ok(), "second reindex: {result2:?}");
    });
    assert_eq!(*order.lock().unwrap(), ["pass1 hold", "release pass1", "pass2 publish hook"]);
    assert_eq!(fixture.vectors.serving_generation(MODEL).unwrap(), fixture.generation + 2);
}

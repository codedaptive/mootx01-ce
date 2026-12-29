use std::sync::{mpsc, Arc, Mutex};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use super::setup::{MODEL, NOW};
use super::setup::drain_settle_fixture::{DrainSettleFixture as Fixture, WAIT};

#[test]
fn owed_settle_refused_by_the_gate_stays_owed() {
    let f = Fixture::new();
    f.make_owed();
    let settles = Arc::new(AtomicUsize::new(0));
    let seen = settles.clone();
    f.engine.set_before_settle_gate(Some(Arc::new(move || { seen.fetch_add(1, Ordering::SeqCst); })));
    let start = f.gate.alternate_worker_asks();
    f.gate.wait_for_worker_asks(start + 6, WAIT);
    assert_eq!(settles.load(Ordering::SeqCst), 0);
    assert_eq!(f.trained(), Some(2));
    f.gate.open();
    f.wait_trained(3);
    f.engine.drop_ingest_queue();
}

#[test]
fn pass_gate_contention_keeps_the_settle_owed() {
    let f = Fixture::new();
    f.make_owed();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    f.engine.set_before_reindex_publish(Some(Box::new(move || {
        entered_tx.send(()).unwrap();
        release_rx.lock().unwrap().recv_timeout(WAIT).unwrap();
    })));
    let engine = f.engine.clone();
    let pass = std::thread::spawn(move || engine.reindex(NOW + 2));
    entered_rx.recv_timeout(WAIT).unwrap();
    let before = f.engine.reindex_pass_tries();
    f.gate.open();
    let deadline = Instant::now() + WAIT;
    while f.engine.reindex_pass_tries() < before + 2 && Instant::now() < deadline {
        std::thread::yield_now();
    }
    let tries = f.engine.reindex_pass_tries() - before;
    f.gate.close();
    release_tx.send(()).unwrap();
    pass.join().unwrap().unwrap();
    f.engine.drop_ingest_queue();
    assert!(tries >= 2, "owed settle tried the held pass gate {tries} times");
}

#[test]
fn non_busy_settle_error_clears_the_owed_settle_once() {
    let f = Fixture::new();
    f.make_owed();
    let settles = Arc::new(AtomicUsize::new(0));
    let seen = settles.clone();
    f.engine.set_before_settle_gate(Some(Arc::new(move || { seen.fetch_add(1, Ordering::SeqCst); })));
    f.engine.arm_train_fault_before_commit(Some(MODEL));
    let start = f.gate.worker_asks();
    f.gate.open();
    f.gate.wait_for_worker_asks(start + 10, WAIT);
    f.gate.close();
    f.engine.drop_ingest_queue();
    assert_eq!(settles.load(Ordering::SeqCst), 1);
    assert_eq!(f.trained(), Some(2));
}


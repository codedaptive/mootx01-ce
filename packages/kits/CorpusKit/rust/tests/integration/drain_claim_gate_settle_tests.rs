use std::sync::{Arc, Mutex, mpsc};

use corpus_kit::BasisStore;
use super::setup::{MODEL, VERSION};
use super::setup::drain_settle_fixture::{DrainSettleFixture as Fixture, WAIT};

#[test]
fn held_gate_stops_the_worker_pass_and_its_settle() {
    let f = Fixture::new();
    let (settled_tx, settled_rx) = mpsc::channel();
    f.engine.set_before_settle_gate(Some(Arc::new(move || { settled_tx.send(()).unwrap(); })));
    let gate = f.gate.clone();
    let (encoded_tx, encoded_rx) = mpsc::channel();
    f.engine.set_on_encoded(move |_, _, _| { gate.close(); encoded_tx.send(()).unwrap(); });
    f.enqueue("c");
    f.gate.open();
    encoded_rx.recv_timeout(WAIT).unwrap();
    f.gate.wait_for_lease_reentry_after_reply(&f.engine, WAIT);
    assert_eq!(f.engine.ingest_queue_depth().unwrap(), (0, 0));
    assert!(settled_rx.try_recv().is_err());
    assert_eq!(f.trained(), Some(2));
    f.gate.open();
    settled_rx.recv_timeout(WAIT).unwrap();
    f.wait_trained(3);
    assert_eq!(BasisStore::new(Arc::clone(&f.storage)).load(MODEL, VERSION).unwrap().unwrap().trained_at_secs, 1_700_000_001);
    f.engine.drop_ingest_queue();
}

#[test]
fn explicit_drain_settles_with_gate_closed() {
    let f = Fixture::new();
    f.enqueue("c");
    f.gate.wait_for_asks(1, WAIT);
    assert_eq!(f.engine.drain_content_queue_once().unwrap(), 1);
    assert_eq!(f.engine.ingest_queue_depth().unwrap(), (0, 0));
    assert_eq!(f.trained(), Some(3));
    f.engine.drop_ingest_queue();
}

#[test]
fn search_during_batch_stops_settle_after_gate_closes() {
    let f = Fixture::new();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    f.engine.set_on_encoded(move |_, _, _| {
        entered_tx.send(()).unwrap();
        release_rx.lock().unwrap().recv_timeout(WAIT).unwrap();
    });
    let (settled_tx, settled_rx) = mpsc::channel();
    f.engine.set_before_settle_gate(Some(Arc::new(move || { settled_tx.send(()).unwrap(); })));
    f.enqueue("c");
    f.gate.open();
    entered_rx.recv_timeout(WAIT).unwrap();
    f.gate.close();
    let search = f.engine.recall("harbour", 10);
    release_tx.send(()).unwrap();
    f.gate.wait_for_lease_reentry_after_reply(&f.engine, WAIT);
    assert!(search.unwrap().iter().any(|hit| hit.id == "a"));
    assert_eq!(f.engine.ingest_queue_depth().unwrap(), (0, 0));
    assert!(settled_rx.try_recv().is_err());
    f.gate.open();
    f.engine.drop_ingest_queue();
}

#[test]
fn search_during_settle_stops_the_next_worker_claim() {
    let f = Fixture::new();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release_rx = Mutex::new(release_rx);
    f.engine.set_before_settle_gate(Some(Arc::new(move || {
        entered_tx.send(()).unwrap();
        release_rx.lock().unwrap().recv_timeout(WAIT).unwrap();
    })));
    f.enqueue("c");
    f.gate.open();
    entered_rx.recv_timeout(WAIT).unwrap();
    f.gate.close();
    f.enqueue("d");
    let search = f.engine.recall("harbour", 10);
    release_tx.send(()).unwrap();
    f.gate.wait_for_lease_reentry_after_reply(&f.engine, WAIT);
    assert!(search.unwrap().iter().any(|hit| hit.id == "a"));
    assert_eq!(f.engine.ingest_queue_depth().unwrap(), (1, 0));
    f.engine.drop_ingest_queue();
}

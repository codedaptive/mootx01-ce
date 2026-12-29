use super::ConcurrencyGate;
use std::sync::{mpsc, Arc};
use std::thread::JoinHandle;

pub(super) fn wait_for_waiters(gate: &ConcurrencyGate, expected: usize) {
    for _ in 0..1_000_000 {
        if gate.slots.waiter_count() == expected {
            break;
        }
        std::thread::yield_now();
    }
    assert_eq!(gate.slots.waiter_count(), expected);
}

pub(super) fn spawn_waiter(gate: &Arc<ConcurrencyGate>, name: &'static str, order_tx: &mpsc::Sender<&'static str>) -> JoinHandle<()> {
    assert!(gate.try_enqueue());
    let worker_gate = Arc::clone(gate);
    let order_tx = order_tx.clone();
    std::thread::spawn(move || {
        worker_gate.wait_for_slot();
        order_tx.send(name).unwrap();
        worker_gate.release();
    })
}

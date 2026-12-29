// codechi:test rit
use super::test_support::{spawn_waiter, wait_for_waiters};
use super::ConcurrencyGate;
use std::sync::mpsc;

#[test]
fn freed_slot_goes_to_the_oldest_waiter() {
    let gate = ConcurrencyGate::new(1, 2);
    assert!(gate.try_acquire());
    let (order_tx, order_rx) = mpsc::channel();

    let waiter_a = spawn_waiter(&gate, "A", &order_tx);
    wait_for_waiters(&gate, 1);
    let waiter_b = spawn_waiter(&gate, "B", &order_tx);
    wait_for_waiters(&gate, 2);
    drop(order_tx);
    gate.release();

    let order = [
        order_rx.recv().unwrap(),
        order_rx.recv().unwrap(),
    ];
    assert_eq!(order, ["A", "B"]);
    waiter_a.join().unwrap();
    waiter_b.join().unwrap();
    assert_eq!(gate.current_depth(), 0);
}

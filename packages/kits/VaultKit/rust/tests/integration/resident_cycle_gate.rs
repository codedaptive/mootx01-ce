use std::sync::mpsc;
use std::thread;

use vault_kit::test_seams::CycleGate;

fn wait_for_count(gate: &CycleGate, count: usize) {
    while gate.waiting_count() != count {
        thread::yield_now();
    }
}

#[test]
fn held_admission_queues_a_second_acquire_until_it_drops() {
    let gate = CycleGate::new();
    gate.open();
    let holder = gate.acquire().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::scope(|scope| {
        let gate = &gate;
        scope.spawn(move || {
            let admission = gate.acquire();
            tx.send(admission.is_some()).unwrap();
        });
        wait_for_count(gate, 1);
        assert!(rx.try_recv().is_err());
        drop(holder);
        assert!(rx.recv().unwrap());
        assert_eq!(gate.waiting_count(), 0);
    });
}

#[test]
fn queued_waiters_are_admitted_fifo() {
    let gate = CycleGate::new();
    gate.open();
    let holder = gate.acquire().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::scope(|scope| {
        for n in 1..=3 {
            let tx = tx.clone();
            let gate = &gate;
            scope.spawn(move || {
                let admission = gate.acquire().unwrap();
                tx.send(n).unwrap();
                drop(admission);
            });
            wait_for_count(&gate, n);
        }
        drop(holder);
        let order: Vec<_> = (0..3).map(|_| rx.recv().unwrap()).collect();
        assert_eq!(order, [1, 2, 3]);
    });
}

#[test]
fn close_wakes_all_waiters_without_revoking_holder() {
    let gate = CycleGate::new();
    gate.open();
    let holder = gate.acquire().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::scope(|scope| {
        for n in 1..=3 {
            let tx = tx.clone();
            let gate = &gate;
            scope.spawn(move || tx.send(gate.acquire().is_none()).unwrap());
            wait_for_count(&gate, n);
        }
        gate.close();
        for _ in 0..3 {
            assert!(rx.recv().unwrap());
        }
        assert!(gate.acquire().is_none());
        drop(holder);
    });
}

#[test]
fn queued_waiter_stays_cancelled_across_reopen_while_holder_remains() {
    let gate = CycleGate::new();
    gate.open();
    let holder = gate.acquire().unwrap();
    let (tx, rx) = mpsc::channel();
    thread::scope(|scope| {
        scope.spawn(|| tx.send(gate.acquire().is_none()).unwrap());
        wait_for_count(&gate, 1);
        gate.close();
        gate.open();
        assert!(rx.recv().unwrap());
        drop(holder);
    });
}

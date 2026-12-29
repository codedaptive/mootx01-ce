// codechi:test rit
//! ConcurrencyGate cap: draining never lets more than max_concurrent connections run at once.

use super::support::GATE_WAIT_BUDGET;

/// Cap regression: draining must not make the gate unbounded.
///
/// Admit many more connections than `max_concurrent` and record the peak number
/// of threads simultaneously past `wait_for_slot`. That peak must never exceed
/// `max_concurrent`. `wait_for_slot` takes its `running` permit while still
/// holding the gate lock, so two waiters woken by the same `notify_all` cannot
/// both pass the cap; this test is what would catch a regression to a
/// check-then-increment split across the lock boundary.
#[test]
fn gate_concurrency_cap_holds_under_contention() {
    use serving_lib::ConcurrencyGate;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::mpsc;
    use std::sync::Arc;

    const MAX_CONCURRENT: usize = 4;
    // 24 admitted against 4 slots — six full rounds of hand-off, enough
    // contention for a broken cap to show up while keeping the test sub-second.
    const ADMITTED: usize = 24;

    let gate = ConcurrencyGate::new(MAX_CONCURRENT, ADMITTED);
    let running_now = Arc::new(AtomicUsize::new(0));
    let peak_running = Arc::new(AtomicUsize::new(0));
    let (entered_tx, entered_rx) = mpsc::channel();
    let (tx, rx) = mpsc::channel::<()>();
    let mut releases = Vec::new();

    for id in 0..ADMITTED {
        assert!(gate.try_enqueue(), "all {ADMITTED} connections must be admitted");
        let gate_c = Arc::clone(&gate);
        let now_c = Arc::clone(&running_now);
        let peak_c = Arc::clone(&peak_running);
        let tx_c = tx.clone();
        let entered = entered_tx.clone();
        let (release_tx, release_rx) = mpsc::channel();
        releases.push(release_tx);
        std::thread::spawn(move || {
            gate_c.wait_for_slot();
            let inside = now_c.fetch_add(1, Ordering::SeqCst) + 1;
            peak_c.fetch_max(inside, Ordering::SeqCst);
            entered.send(id).unwrap();
            // Keep a whole wave in flight: overlap does not depend on scheduling
            // several workers inside a millisecond-sized sleep.
            release_rx.recv_timeout(GATE_WAIT_BUDGET).expect("release occupied slot");
            now_c.fetch_sub(1, Ordering::SeqCst);
            gate_c.release();
            let _ = tx_c.send(());
        });
    }
    drop(tx);
    drop(entered_tx);

    for _ in 0..ADMITTED / MAX_CONCURRENT {
        let occupied: Vec<usize> = (0..MAX_CONCURRENT).map(|_| {
            entered_rx.recv_timeout(GATE_WAIT_BUDGET).expect("wave must acquire its slots")
        }).collect();
        for id in occupied {
            releases[id].send(()).unwrap();
        }
    }
    for i in 0..ADMITTED {
        rx.recv_timeout(GATE_WAIT_BUDGET).unwrap_or_else(|e| {
            panic!("only {i} of {ADMITTED} connections completed within {GATE_WAIT_BUDGET:?} ({e:?})")
        });
    }

    let peak = peak_running.load(Ordering::SeqCst);
    assert!(
        peak <= MAX_CONCURRENT,
        "peak simultaneous running connections was {peak}, which exceeds max_concurrent={MAX_CONCURRENT}"
    );
    // A peak of 1 would mean the threads never actually overlapped, so the
    // upper-bound assertion above would have proved nothing.
    assert!(
        peak > 1,
        "test did not create real contention (peak={peak}); the cap assertion is vacuous"
    );
    assert_eq!(gate.current_depth(), 0, "gate depth must return to 0");
}

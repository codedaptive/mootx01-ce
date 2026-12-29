// codechi:test rit
//! ConcurrencyGate drain: a queued connection takes the freed slot, and waiters in excess of max_concurrent all proceed.

use super::support::{GATE_BLOCK_CHECK, GATE_WAIT_BUDGET};

/// Queue drain: a connection enqueued in the soft queue receives its
/// slot and completes successfully after a running connection releases.
///
/// Shape: gate(max_concurrent=1, max_queued=1) → connection A acquires the slot
/// via try_acquire (= try_enqueue + wait_for_slot combined, non-blocking because
/// there is a free slot) → connection B enqueues (non-blocking) + spawns a thread
/// calling wait_for_slot → A releases → B's wait_for_slot returns and B's flag is
/// set within a bounded time. The still-blocked check before the release is
/// best-effort (see `GATE_BLOCK_CHECK`); B's completion is checked after A
/// releases, within a bounded wait.
#[test]
fn queue_drain_after_slot_frees() {
    use serving_lib::ConcurrencyGate;
    use std::sync::{Arc, atomic::{AtomicBool, Ordering}};
    use std::time::Duration;

    let gate = ConcurrencyGate::new(1, 1);

    // Connection A: acquire the sole concurrency slot (non-blocking — free slot).
    assert!(gate.try_acquire(), "A must acquire the slot immediately");

    // Connection B: enqueue into the soft queue (non-blocking depth check).
    assert!(gate.try_enqueue(), "B must enqueue into the soft queue");
    assert_eq!(gate.current_depth(), 2);

    let slot_granted = Arc::new(AtomicBool::new(false));
    let flag_clone = Arc::clone(&slot_granted);
    let gate_clone = Arc::clone(&gate);
    let (started_tx, started_rx) = std::sync::mpsc::channel();
    let (passed_tx, passed_rx) = std::sync::mpsc::channel();
    let (finished_tx, finished_rx) = std::sync::mpsc::channel();

    let b_thread = std::thread::spawn(move || {
        started_tx.send(()).unwrap();
        gate_clone.wait_for_slot();
        passed_tx.send(()).unwrap();
        flag_clone.store(true, Ordering::Relaxed);
        gate_clone.release();
        finished_tx.send(()).unwrap();
    });

    started_rx.recv_timeout(Duration::from_secs(2)).expect("B must start");
    // Best-effort: passes vacuously if B has not reached wait_for_slot yet.
    assert_eq!(passed_rx.recv_timeout(GATE_BLOCK_CHECK), Err(std::sync::mpsc::RecvTimeoutError::Timeout),
        "B must remain blocked while A holds the sole slot");
    assert!(!slot_granted.load(Ordering::Relaxed), "B must not have its slot yet");

    // Release A's slot → B's wait_for_slot wakes.
    gate.release();

    finished_rx.recv_timeout(Duration::from_secs(2)).expect("B must complete after A releases");
    b_thread.join().expect("B thread must not panic");
    assert!(slot_granted.load(Ordering::Relaxed), "B must have been granted its slot");
    assert_eq!(gate.current_depth(), 0, "gate depth must be 0 after both released");
}

/// Drain regression: waiters in EXCESS of `max_concurrent` must all proceed
/// once the running slots release.
///
/// The minimal shape of a gate that must drain. `max_concurrent = 2`, `max_queued = 8`: fill both running
/// slots, admit 3 more connections whose threads call `wait_for_slot`, then
/// release both running slots. The still-blocked check before the release is
/// best-effort (see `GATE_BLOCK_CHECK`); the drain loop after release checks
/// that every waiter passes within a bounded wait.
///
/// Against a gate with one counter serving as both depth and admission —
/// the counter reads 5, the two releases take it to 3, and `3 > 2` is still
/// true, so no waiter ever wakes and all three `recv_timeout` calls time out.
/// With running and admitted separated, `running` falls to 0 and the waiters
/// drain: two take slots immediately, the third takes one as those complete.
#[test]
fn gate_drains_when_waiters_exceed_max_concurrent() {
    use serving_lib::ConcurrencyGate;
    use std::sync::mpsc;
    use std::sync::Arc;

    // 3 waiters against 2 running slots: the excess is what the gate must drain.
    const WAITERS: usize = 3;

    let gate = ConcurrencyGate::new(2, 8);

    // Occupy both running slots (non-blocking: the slots are free).
    assert!(gate.try_acquire(), "first running slot must be granted");
    assert!(gate.try_acquire(), "second running slot must be granted");

    let (tx, rx) = mpsc::channel::<usize>();
    let (started_tx, started_rx) = mpsc::channel();
    let (finished_tx, finished_rx) = mpsc::channel();

    for id in 0..WAITERS {
        // Admit on this thread so the depth is deterministic before any
        // waiter thread starts — mirrors the accept loop enqueueing and the
        // worker thread waiting.
        assert!(gate.try_enqueue(), "waiter {id} must be admitted into the queue");
        let gate_c = Arc::clone(&gate);
        let tx_c = tx.clone();
        let started = started_tx.clone();
        let finished = finished_tx.clone();
        std::thread::spawn(move || {
            started.send(()).unwrap();
            gate_c.wait_for_slot();
            // Report BEFORE releasing: the signal means "got past the gate",
            // not "finished".
            let _ = tx_c.send(id);
            gate_c.release();
            let _ = finished.send(());
        });
    }
    // Drop the original sender so the channel closes if every waiter thread
    // dies; recv_timeout then returns Disconnected instead of waiting out the
    // full budget.
    drop(tx);

    assert_eq!(
        gate.current_depth(),
        2 + WAITERS,
        "depth must count the 2 running plus all {WAITERS} queued waiters"
    );

    for _ in 0..WAITERS {
        started_rx.recv_timeout(GATE_WAIT_BUDGET).expect("waiter must start");
    }
    // Best-effort: passes vacuously if a waiter has not reached wait_for_slot yet.
    assert_eq!(rx.recv_timeout(GATE_BLOCK_CHECK), Err(mpsc::RecvTimeoutError::Timeout),
        "no waiter may progress while both running slots are held");

    // Free both running slots. This is the moment a one-counter gate would fail
    // to drain.
    gate.release();
    gate.release();

    let mut proceeded = Vec::new();
    for _ in 0..WAITERS {
        match rx.recv_timeout(GATE_WAIT_BUDGET) {
            Ok(id) => proceeded.push(id),
            Err(e) => panic!(
                "gate failed to drain: only {} of {WAITERS} waiters were granted a slot \
                 within {GATE_WAIT_BUDGET:?} ({e:?}). This is the deadlock the \
                 two-quantity gate exists to prevent.",
                proceeded.len()
            ),
        }
    }
    proceeded.sort_unstable();
    assert_eq!(
        proceeded,
        (0..WAITERS).collect::<Vec<_>>(),
        "every queued waiter must be granted a slot exactly once"
    );

    // Completion is signalled after release, so the depth read cannot race it.
    for _ in 0..WAITERS {
        finished_rx.recv_timeout(GATE_WAIT_BUDGET).expect("waiter must release");
    }
    assert_eq!(gate.current_depth(), 0, "gate depth must return to 0");
}

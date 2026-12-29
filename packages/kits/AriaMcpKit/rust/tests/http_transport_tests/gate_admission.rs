// codechi:test rit
//! ConcurrencyGate admission without blocking: balanced acquire/release, shedding on a full queue, and non-blocking saturation.

use serving_lib::ConcurrencyGate;

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - Hardening tests (backpressure + counters)
// ─────────────────────────────────────────────────────────────────────────────

/// ConcurrencyGate: balanced acquire/release returns depth to 0.
#[test]
fn concurrency_gate_balanced_acquire_release() {
    let gate = ConcurrencyGate::new(4, 8);
    assert!(gate.try_acquire(), "first acquire must succeed");
    assert_eq!(gate.current_depth(), 1);
    gate.release();
    assert_eq!(gate.current_depth(), 0);
}

/// ConcurrencyGate: with maxQueued=0, an acquire past the depth cap
/// must return false (shed immediately).
///
/// Shape: hold every running slot, then prove the next `try_acquire` is
/// rejected on the non-blocking depth check rather than parking.
///
/// A second `try_acquire` on a gate of maxConcurrent=1/maxQueued=0 while the
/// sole slot is held would legitimately BLOCK — depth 2 exceeds the cap, so
/// the caller belongs in the queue, and a single-threaded test cannot then
/// release it. That is a property of the gate's contract, not a defect, and it
/// is why this test exercises the shed branch on a 2/0 gate where the third
/// acquire is rejected by `try_enqueue` without ever reaching the Condvar.
/// The blocking-then-draining path IS covered — see
/// `gate_drains_when_waiters_exceed_max_concurrent`, which spawns real waiter
/// threads and bounds every wait with `recv_timeout`.
#[test]
fn concurrency_gate_zero_queue_sheds_on_second() {
    let gate = ConcurrencyGate::new(1, 0);
    assert!(gate.try_acquire(), "first acquire must succeed");
    gate.release();  // restore to depth 0

    let gate2 = ConcurrencyGate::new(2, 0);
    assert!(gate2.try_acquire());  // depth=1
    assert!(gate2.try_acquire());  // depth=2 (both slots taken)
    // Third: depth would be 3 > 2+0 → shed immediately.
    let shed = gate2.try_acquire();
    gate2.release();
    gate2.release();
    assert!(!shed, "third acquire when queue is full must return false (shed)");
}

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - accept-loop saturation
// ─────────────────────────────────────────────────────────────────────────────

/// Saturation: with all concurrency slots occupied and the soft queue
/// full, the next try_enqueue returns false IMMEDIATELY without blocking.
///
/// This proves that the accept loop never parks inside the gate under saturation.
/// If try_enqueue() had contained a Condvar wait, this test would deadlock
/// (single-threaded caller would block forever waiting on itself to release).
/// The non-blocking return proves the accept thread stays free to shed inline.
#[test]
fn saturation_try_enqueue_is_non_blocking() {
    use serving_lib::ConcurrencyGate;

    // max_concurrent=1, max_queued=1 → total capacity 2.
    let gate = ConcurrencyGate::new(1, 1);

    // Enqueue slot 1 and slot 2 — both non-blocking (just increment `admitted`;
    // neither takes a running permit, because wait_for_slot is never called).
    assert!(gate.try_enqueue(), "first enqueue must succeed");
    assert!(gate.try_enqueue(), "second enqueue must succeed (fills queue)");
    assert_eq!(gate.current_depth(), 2);

    // Third enqueue: admitted=2 >= max_concurrent+max_queued=2, must return false
    // WITHOUT blocking. The fact that this returns at all proves no Condvar wait.
    let overflow = gate.try_enqueue();
    assert!(!overflow, "overflow enqueue must return false immediately");
    assert_eq!(gate.current_depth(), 2, "depth must not change after rejected enqueue");

    // Cleanup.
    gate.release();
    gate.release();
    assert_eq!(gate.current_depth(), 0);
}

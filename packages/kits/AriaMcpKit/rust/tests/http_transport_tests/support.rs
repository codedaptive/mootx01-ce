//! Shared setup for the HTTP transport tests: the wait budgets for the
//! blocking assertions in the gate drain and cap tests.

/// Bounds the blocking assertions in `gate_drain.rs` and `gate_cap.rs`, except the two
/// 2 s `recv_timeout` waits in `queue_drain_after_slot_frees` (B starts, B completes). A regression must FAIL the suite, never hang CI: with a single-counter gate the
/// waiters park forever, so an unbounded `join()` would wedge the test runner
/// instead of reporting a failure. 5 s is far above the microseconds these
/// hand-offs actually take, while still failing fast.
pub(super) const GATE_WAIT_BUDGET: std::time::Duration = std::time::Duration::from_secs(5);

/// Budget for the best-effort still-blocked check: after each worker signals that
/// it started, a negative receive of this length expects no worker past
/// `wait_for_slot`. A worker descheduled between its start signal and
/// `wait_for_slot` makes the check pass vacuously. The gate exposes no
/// parked-waiter state (`current_depth` counts admission, which `try_enqueue` takes
/// on the caller's thread), so a non-vacuous check needs a gate seam this code
/// does not have. After release, bounded waits check the drain loop in
/// `gate_drains_when_waiters_exceed_max_concurrent` (every waiter passes) and
/// completion in `queue_drain_after_slot_frees` (B completes), both in `gate_drain.rs`.
pub(super) const GATE_BLOCK_CHECK: std::time::Duration = std::time::Duration::from_millis(50);

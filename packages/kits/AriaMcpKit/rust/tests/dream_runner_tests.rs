//! dream_runner_tests.rs — integration tests for `aria_mcp::dream_runner`.
//!
//! Tests drive `run_one_dreaming_cycle_with_after_open` (the real dream path) against real
//! SQLite estates with six negative/positive coverage cases:
//!
//!   1. Non-empty queue → REM-ALPHA runs (`cycle_ran = true`, queue drains).
//!   2. Empty queue → no-op gate (`cycle_ran = false`, no cycle).
//!   3. Nonexistent estate path → no-op, no panic.
//!   4. Lease stampede prevention → `DrainLease::try_acquire` returns false
//!      when another owner holds a fresh lease; the dream cycle does not run
//!      a second time concurrently.
//!   5. One run's `dreamStart` and `dreamEnd` markers both carry
//!      `session=<id>` for the exact id the caller passed.
//!   6. The dreaming sink writes the cycle instant into diary and proposal
//!      rows in epoch milliseconds, not seconds (R-221 item 3).
//!
//! # Isolation
//!
//! Every test that opens a SQLite estate uses its own per-estate subdirectory
//! so its `queue.sqlite` sibling is unique. Sharing a temp dir across estates
//! would let orphaned queue rows from one test corrupt another.
//!
//! The four SQLite-opening children set the catalog configuration override; every
//! registry constructor on an unrelated thread reads its process fallback.
//!
//! # Determinism
//!
//! `now_epoch_secs` is a fixed constant (1_700_000_000.0) — no wall-clock in
//! assertions. The dreaming cycle is insensitive to the exact instant; the
//! recall-trace reward window is bounded by this constant. The dream session
//! id is the fixed `SESSION_ID`, because the caller mints it, not the runner.

mod support;

mod cycle_gate;
mod drain_lease;
mod session_markers;
mod sink_millis;

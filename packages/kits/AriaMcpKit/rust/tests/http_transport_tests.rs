//! In-process HTTP transport hardening tests: no socket is bound.
//!
//! They cover:
//!   - ConcurrencyGate: acquire/release balance, shed on full queue, drain when
//!     queued waiters exceed max_concurrent, and the concurrency cap under
//!     contention (every blocking assertion timeout-bounded — see
//!     GATE_WAIT_BUDGET)
//!
//! The tests live in `http_transport_tests/`; `support.rs` holds the wait
//! budgets (GATE_WAIT_BUDGET, GATE_BLOCK_CHECK).

mod support;
mod gate_admission;
mod gate_drain;
mod gate_cap;

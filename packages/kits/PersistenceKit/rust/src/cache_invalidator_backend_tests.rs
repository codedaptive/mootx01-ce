//! R-14 backend wiring tests (pk-cache-invalidator-order items 6-9, Rust port).
//!
//! PERSISTENCEKIT_SPEC B-14: whenever caching is enabled, each backend starts a
//! `CacheInvalidator` over its own observer. The invalidator is subscribed
//! before `new` returns, covers tables migrated later, and is owned for the
//! storage's lifetime. These tests reach that wiring through crate-private
//! seams:
//!
//! - `cache_invalidator_probe()` is `None` when caching is disabled and an
//!   `InvalidatorProbe` when it is enabled. The probe reports `has_exited()`
//!   (the invalidator thread has returned) and `cache_alive()` (the storage's
//!   `CachingRowStore` still upgrades).
//! - `base_row_store()` is the uncached row store over the storage's connection,
//!   observers and transaction coordinator. A write through it reaches the
//!   observers and bypasses the hot tier, and the synchronous write-path
//!   invalidation (B-13) does not run for it. Only the invalidator can evict an
//!   entry that such a write leaves stale.
//! - `connection_probe()` (SQLite) is a `Weak` to the connection state.
//! - `InvalidatorProbe::loop_passes()` counts the runner's loop passes, and
//!   `InvalidatorProbe::caching_row_store()` upgrades to the hot tier that
//!   `row_store()` returns.
//! - `InvalidatorProbe::last_applied()` names the table and row key of the last
//!   change the runner applied, recorded after that change's eviction. A round
//!   waits on its own seed change here before it warms the row (F-7), so the
//!   runner cannot evict the warm entry after the precondition check.
//!
//! No test uses a sleep as its assertion. Each wait is a bounded poll on a
//! condition, and a wait that reaches `BOUND` fails the test. One test,
//! `r14_idle_runner_makes_no_wake_ups_*`, lets `IDLE_WINDOW` of real time pass;
//! its assertion is the loop-pass count over that window, not the time.

mod close_and_drop;
mod construction;
mod foreign_write;
mod idle_runner;
mod merge_shard;
mod support_backends;
mod support_rounds;
mod support_rows;

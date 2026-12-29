//! PersistenceStatsSink — StatsSink conformance backed by StatsStore.
//!
//! ## I/O model
//!
//! `StatsSink::receive` takes `&self` and is synchronous, and `SqliteStorage`
//! is mutex-backed, so `receive` performs its I/O inline: the emitter's thread
//! does the write before `receive` returns, and no thread is spawned.
//!
//! ## Monitoring flag semantics
//!
//! On each `receive` call, reads the "monitoring" row from the store. Inserts
//! only when the value is "1"; an absent row or any other value drops the sample.
//!
//! ## Errors
//!
//! `receive` never panics and never surfaces an error; a failed sample is dropped.
//! Errors are classified:
//!
//! - The store's not-open refusal (`StatsStore::is_not_open_refusal`), from the
//!   flag read or the insert: counted, and logged to stderr ONCE per condition.
//!   A condition starts at the first refusal after construction or after the
//!   last successful flag read; later refusals in it log nothing, so an unopened
//!   or closed store does not flood stderr with one line per sample.
//! - Any other (transient) error: one stderr line per sample, labelled by the
//!   step that failed (flag read or store write).
//!
//! Every stderr line is best effort: a failed write (EPIPE on a pipe whose reader
//! has exited, for one) is dropped, never panicked, and changes no count.

mod log_line;
mod persistence_stats_sink_impl;
mod stats_sink_impl;

use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Arc;

use crate::store::StatsStore;

/// A `StatsSink` that persists each `StatSample` to a `StatsStore`.
///
/// ## Usage
///
/// ```rust,ignore
/// use observer_sink::{StatsStore, PersistenceStatsSink};
/// use intellectus_lib::Intellectus;
/// use std::sync::Arc;
///
/// let store = StatsStore::new("path/to/stats.sqlite").unwrap();
/// store.open().unwrap();
/// store.set_monitoring_enabled(true).unwrap();
///
/// let sink = Arc::new(PersistenceStatsSink::new(Arc::new(store), "my-app".to_string()));
/// Intellectus::install(sink);
/// Intellectus::set_enabled(true);
/// ```
pub struct PersistenceStatsSink {
    store: Arc<StatsStore>,
    dropbox_id: String,
    /// Samples dropped because the store returned the not-open refusal.
    not_open_refusals: AtomicU64,
    /// Refusal lines logged: one per refusal condition.
    not_open_refusal_logs: AtomicU64,
    /// Set while a refusal condition is in progress (its line already logged);
    /// cleared by a successful flag read. In-memory sink state, never persisted.
    refusal_logged: AtomicBool,
}

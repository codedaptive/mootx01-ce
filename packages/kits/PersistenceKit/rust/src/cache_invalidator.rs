//! CacheInvalidator: drives external invalidation of a `CachingRowStore`
//! from `StorageObserver` change events.
//!
//! Used when an external writer
//! (one that bypasses the `CachingRowStore` instance) mutates the
//! backing store, ensuring the hot tier never serves stale data.
//!
//! Rust's `StorageObserver` delivers changes via `std::sync::mpsc::Receiver`.
//! The public `CacheInvalidator` provides two caller-driven modes:
//!
//!   - `process_pending()` — drain all ready messages without blocking.
//!     Useful in test code where the caller controls ordering.
//!   - `run_to_completion()` — block until the sender closes (channel
//!     disconnected), for a caller-owned channel on a background thread:
//!     `std::thread::spawn(move || invalidator.run_to_completion())`.
//!     It retains the cache until the channel disconnects, so it is not
//!     for a cache whose backend owns the sender's registry.
//!
//! The module also holds the crate-private `CacheInvalidatorRunner`, which
//! every backend (SQLite, InMemory, PostgreSQL) starts when the storage is
//! constructed (`new`) with caching enabled. Its thread holds only a `Weak`
//! to the cache and blocks on the receiver while idle. The storage's `close()`
//! and the runner's drop unsubscribe its sender before joining the thread, so
//! disconnection wakes it without polling. The wait is blocking, so the thread
//! notices a gone cache (its `Weak` no longer upgrades) only at its next
//! wake-up: the next change, or a stop. The storage owns the cache for its
//! lifetime, and its drop calls `stop()`, which is that wake-up.
//!
//! Every form calls `CachingRowStore::invalidate` for each `TableChange`,
//! which evicts the affected row (or the whole table when `row_key` is
//! `None`).

mod caller_driven;
mod invalidator_probe;
mod runner;

pub(crate) use invalidator_probe::InvalidatorProbe;
pub(crate) use runner::CacheInvalidatorRunner;

use crate::caching_row_store::CachingRowStore;
use crate::observer::TableChange;
use std::sync::{mpsc::Receiver, Arc};

/// Drives external invalidation of a `CachingRowStore` from a stream of
/// `TableChange` events. Create via `CacheInvalidator::new`.
pub struct CacheInvalidator {
    cache: Arc<CachingRowStore>,
    receiver: Receiver<TableChange>,
}

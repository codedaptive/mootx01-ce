//! `CacheInvalidator`: construction and the two caller-driven processing modes.

use super::CacheInvalidator;
use crate::caching_row_store::CachingRowStore;
use crate::observer::TableChange;
use std::sync::{mpsc::Receiver, Arc};

impl CacheInvalidator {
    /// Bind `receiver` to a strongly owned `cache` for caller-driven processing.
    /// Call `process_pending()` or `run_to_completion()` explicitly. Backends
    /// instead start an internal weak-backed runner to avoid retaining storage.
    pub fn new(cache: Arc<CachingRowStore>, receiver: Receiver<TableChange>) -> Self {
        CacheInvalidator { cache, receiver }
    }

    /// Drain all currently-available messages without blocking. Returns the
    /// number of invalidations applied. Useful in tests where the caller
    /// controls sequencing.
    pub fn process_pending(&self) -> usize {
        let mut count = 0;
        while let Ok(change) = self.receiver.try_recv() {
            self.cache.invalidate(change.table.as_str(), change.row_key);
            count += 1;
        }
        count
    }

    /// Block until the sender side of the channel is closed (disconnected),
    /// processing every `TableChange` as it arrives. Retains `cache` until then;
    /// do not use this form for a backend whose cache owns the sender's registry.
    /// For independent caller-owned channels it can run on a background thread:
    ///
    /// ```ignore
    /// let invalidator = CacheInvalidator::new(cache.clone(), receiver);
    /// std::thread::spawn(move || invalidator.run_to_completion());
    /// ```
    pub fn run_to_completion(self) {
        while let Ok(change) = self.receiver.recv() {
            self.cache.invalidate(change.table.as_str(), change.row_key);
        }
    }
}

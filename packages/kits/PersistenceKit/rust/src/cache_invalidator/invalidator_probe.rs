//! `InvalidatorProbe`: what a running `CacheInvalidatorRunner` exposes to the tests.

use crate::caching_row_store::CachingRowStore;
#[cfg(test)]
use crate::observer::TableChange;
#[cfg(test)]
use crate::types::RowKey;
#[cfg(test)]
use std::sync::atomic::AtomicU64;
use std::sync::atomic::AtomicBool;
#[cfg(test)]
use std::sync::atomic::Ordering;
#[cfg(test)]
use std::sync::Mutex;
use std::sync::{Arc, Weak};

/// The table and optional row key of a change applied by the test probe.
#[cfg(test)]
type AppliedChange = (String, Option<RowKey>);

#[derive(Clone)]
pub(crate) struct InvalidatorProbe {
    pub(super) cache: Weak<CachingRowStore>,
    pub(super) exited: Arc<AtomicBool>,
    /// Passes of the runner's loop, counted under `cfg(test)` only.
    #[cfg(test)]
    pub(super) passes: Arc<AtomicU64>,
    /// The table and row key of the last change the runner applied, under
    /// `cfg(test)` only.
    #[cfg(test)]
    pub(super) applied: Arc<Mutex<Option<AppliedChange>>>,
}

impl InvalidatorProbe {
    #[cfg(test)]
    pub(crate) fn has_exited(&self) -> bool {
        self.exited.load(Ordering::Acquire)
    }

    #[cfg(test)]
    pub(crate) fn cache_alive(&self) -> bool {
        self.cache.strong_count() != 0
    }

    /// Passes of the runner's loop so far (the initial wait and each change).
    #[cfg(test)]
    pub(crate) fn loop_passes(&self) -> u64 {
        self.passes.load(Ordering::Acquire)
    }

    /// The table and row key of the last change the runner applied, or `None`
    /// before its first. It is recorded after `invalidate` returns, so a reader
    /// that sees a change here also sees that change's eviction.
    #[cfg(test)]
    pub(crate) fn last_applied(&self) -> Option<AppliedChange> {
        self.applied.lock().unwrap().clone()
    }

    #[cfg(test)]
    pub(super) fn note_applied(&self, change: &TableChange) {
        *self.applied.lock().unwrap() = Some((change.table.clone(), change.row_key));
    }

    /// The `CachingRowStore` this runner drives, or `None` once it is gone.
    #[cfg(test)]
    pub(crate) fn caching_row_store(&self) -> Option<Arc<CachingRowStore>> {
        self.cache.upgrade()
    }
}

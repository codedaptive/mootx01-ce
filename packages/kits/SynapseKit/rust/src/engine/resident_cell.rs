//! ResidentCell — the single owner of the live resident array when a
//! `ResidentArrayStore` and a `BruteForceIndex` serve the same records.
//!
//! Why a shared cell: handing the index a snapshot of the store's array
//! (`ResidentArrayStore::snapshot` is a full `clone`) costs the size of the
//! whole array on every append, so indexing slows as the estate grows.
//! The cell removes the second copy instead: the store
//! owns the array here and appends in place under the write lock, and an
//! index that follows the cell scans it under the read lock. A search sees the
//! array before or after an append, never a half-grown one, and the append
//! copies nothing.

use crate::engine::resident::ResidentVectorArray;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock, RwLockReadGuard, RwLockWriteGuard};

#[derive(Debug)]
struct CellInner {
    array: RwLock<ResidentVectorArray>,
    /// Bumped on every write acquisition; see `ResidentCell::generation`.
    generation: AtomicU64,
}

/// A reference-counted, lock-guarded holder of one `ResidentVectorArray`.
/// Cloning the cell clones the handle, not the array.
#[derive(Debug, Clone)]
pub struct ResidentCell {
    inner: Arc<CellInner>,
}

impl ResidentCell {
    /// Create a cell holding `array`.
    pub fn new(array: ResidentVectorArray) -> Self {
        ResidentCell {
            inner: Arc::new(CellInner { array: RwLock::new(array), generation: AtomicU64::new(0) }),
        }
    }

    /// Shared access to the array. Holding the guard blocks writers, so a
    /// scan through it reads one consistent array.
    pub fn read(&self) -> RwLockReadGuard<'_, ResidentVectorArray> {
        self.inner.array.read().unwrap_or_else(|e| e.into_inner())
    }

    /// Exclusive access to the array, for in-place mutation. Bumps the
    /// generation.
    pub fn write(&self) -> RwLockWriteGuard<'_, ResidentVectorArray> {
        let guard = self.inner.array.write().unwrap_or_else(|e| e.into_inner());
        self.inner.generation.fetch_add(1, Ordering::AcqRel);
        guard
    }

    /// Changes whenever a writer takes the array. A reader that derived a
    /// cache from the array (the index's per-item slot map) compares it to
    /// detect that the store has appended or tombstoned since. Read before
    /// the array: a write landing between the two reads leaves the cache
    /// stamped older than its content, which only costs one extra rebuild.
    pub fn generation(&self) -> u64 {
        self.inner.generation.load(Ordering::Acquire)
    }

    /// True when `other` is a handle to the same array.
    pub fn same_cell(&self, other: &ResidentCell) -> bool {
        Arc::ptr_eq(&self.inner, &other.inner)
    }
}

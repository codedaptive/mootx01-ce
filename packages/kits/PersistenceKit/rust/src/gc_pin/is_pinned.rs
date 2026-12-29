//! is_pinned: whether a row's HLC is at or after the GC pin boundary.

use super::minimum_retainable_hlc;
use crate::row_store::RowStore;
use crate::error::StorageResult;
use substrate_types::hlc::HLC;

/// Check whether a row at the given HLC is pinned (must not be vacuumed).
/// A row is pinned if its HLC >= the minimum retainable HLC, compared in
/// full HLC order (physical, logical, node).
/// When no snapshots exist, nothing is pinned (returns false).
pub fn is_pinned(row_store: &dyn RowStore, row_hlc: HLC) -> StorageResult<bool> {
    Ok(minimum_retainable_hlc(row_store)?.is_some_and(|min_hlc| row_hlc >= min_hlc))
}

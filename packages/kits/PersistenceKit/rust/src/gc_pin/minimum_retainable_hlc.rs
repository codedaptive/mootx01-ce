//! minimum_retainable_hlc: the HLC of the first record of `list_snapshots`, the GC pin boundary.

use crate::error::StorageResult;
use crate::row_store::RowStore;
use crate::snapshot_registry::list_snapshots;
use substrate_types::hlc::HLC;

/// Returns the minimum HLC across all snapshots (the GC pin boundary): the
/// HLC of the first record of `list_snapshots`, which lists every snapshot
/// in full HLC order. Rows with HLC >= this value must not be vacuumed.
/// Returns None only for an empty registry (all rows are vacuumable).
/// Returns whatever error `list_snapshots` returns: a
/// `StorageError::CorruptStoredValue` for any row that does not decode.
pub fn minimum_retainable_hlc(row_store: &dyn RowStore) -> StorageResult<Option<HLC>> {
    Ok(list_snapshots(row_store)?.first().map(|record| record.hlc))
}

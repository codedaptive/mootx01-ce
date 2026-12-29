//! delete_snapshot: deletes a snapshot's attestations, then its registry row.

use super::{SnapshotId, SNAPSHOT_ATTESTATIONS_TABLE, SNAPSHOT_REGISTRY_TABLE};
use crate::error::StorageResult;
use crate::predicate::StoragePredicate;
use crate::row_store::RowStore;
use crate::types::{Column, TypedValue};

/// Delete a snapshot and its attestations. Returns true if the
/// snapshot existed (and was deleted).
pub fn delete_snapshot(
    row_store: &dyn RowStore,
    snapshot_id: &SnapshotId,
) -> StorageResult<bool> {
    // Delete attestations first (child rows).
    row_store.delete(
        SNAPSHOT_ATTESTATIONS_TABLE,
        &StoragePredicate::Eq(
            Column::new(SNAPSHOT_ATTESTATIONS_TABLE, "snapshot_id"),
            TypedValue::Text(snapshot_id.raw_value.clone()),
        ),
    )?;
    // Delete registry row.
    let deleted = row_store.delete(
        SNAPSHOT_REGISTRY_TABLE,
        &StoragePredicate::Eq(
            Column::new(SNAPSHOT_REGISTRY_TABLE, "snapshot_id"),
            TypedValue::Text(snapshot_id.raw_value.clone()),
        ),
    )?;
    Ok(deleted > 0)
}

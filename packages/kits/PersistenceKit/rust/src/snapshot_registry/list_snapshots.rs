//! list_snapshots: every snapshot, in full HLC order then snapshot_id.

use super::corrupt_registry_value::corrupt_registry_value;
use super::decode_registry_hlc::decode_registry_hlc;
use super::registry_order::registry_order;
use super::{SnapshotId, SnapshotRecord, SNAPSHOT_REGISTRY_TABLE};
use crate::error::StorageResult;
use crate::row_store::RowStore;
use crate::types::{StorageRow, TypedValue};

/// List all snapshots in full HLC order ascending (physical, logical,
/// node), with snapshot_id breaking HLC ties.
///
/// Every row must decode: a row whose HLC columns, snapshot_id or
/// created_at fail to decode makes the list return that
/// `StorageError::CorruptStoredValue`. No row is left out.
pub fn list_snapshots(row_store: &dyn RowStore) -> StorageResult<Vec<SnapshotRecord>> {
    let rows = row_store.query(SNAPSHOT_REGISTRY_TABLE, None, &registry_order(), None, None)?;
    rows.iter().map(decode_snapshot_record).collect()
}

/// One registry row as a record, decoded in the order HLC, snapshot_id,
/// created_at; the first column that fails is the error. snapshot_id must be
/// `Text`. created_at must be `Timestamp` (epoch milliseconds), read back as
/// epoch seconds rounded toward negative infinity. label is optional: any
/// value other than `Text` reads as no label.
fn decode_snapshot_record(row: &StorageRow) -> StorageResult<SnapshotRecord> {
    let hlc = decode_registry_hlc(row)?;
    let id = match column(row, "snapshot_id") {
        TypedValue::Text(s) => s.clone(),
        other => return Err(corrupt_registry_value("snapshot_id", other)),
    };
    let created_at = match column(row, "created_at") {
        TypedValue::Timestamp(ms) => ms.div_euclid(1000),
        other => return Err(corrupt_registry_value("created_at", other)),
    };
    let label = match row.get("label") {
        Some(TypedValue::Text(l)) => Some(l.clone()),
        _ => None,
    };
    Ok(SnapshotRecord {
        snapshot_id: SnapshotId::new(id),
        hlc,
        label,
        created_at,
    })
}

/// A column's value, with an absent column read as `Null` so its corrupt
/// stored_text is "null".
fn column<'a>(row: &'a StorageRow, name: &str) -> &'a TypedValue {
    row.get(name).unwrap_or(&TypedValue::Null)
}

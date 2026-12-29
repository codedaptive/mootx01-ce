//! snapshot_attestations: the attestation rows of one snapshot.

use super::{SnapshotAttestation, SnapshotId, SNAPSHOT_ATTESTATIONS_TABLE};
use crate::error::StorageResult;
use crate::predicate::{OrderClause, StoragePredicate};
use crate::row_store::RowStore;
use crate::types::{Column, StorageRow, TypedValue};

/// Read attestations for a given snapshot.
pub fn snapshot_attestations(
    row_store: &dyn RowStore,
    snapshot_id: &SnapshotId,
) -> StorageResult<Vec<SnapshotAttestation>> {
    let rows = row_store.query(
        SNAPSHOT_ATTESTATIONS_TABLE,
        Some(&StoragePredicate::Eq(
            Column::new(SNAPSHOT_ATTESTATIONS_TABLE, "snapshot_id"),
            TypedValue::Text(snapshot_id.raw_value.clone()),
        )),
        &[
            OrderClause::ascending(Column::new(SNAPSHOT_ATTESTATIONS_TABLE, "subject_kind")),
            OrderClause::ascending(Column::new(SNAPSHOT_ATTESTATIONS_TABLE, "subject_id")),
        ],
        None,
        None,
    )?;
    Ok(rows.iter().filter_map(decode_attestation).collect())
}

fn decode_attestation(row: &StorageRow) -> Option<SnapshotAttestation> {
    let sid = match row.get("snapshot_id") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return None,
    };
    let kind = match row.get("subject_kind") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return None,
    };
    let sub_id = match row.get("subject_id") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return None,
    };
    let root = match row.get("merkle_root") {
        Some(TypedValue::Text(s)) => s.clone(),
        _ => return None,
    };
    let key_version = match row.get("key_version") {
        Some(TypedValue::Int(kv)) => Some(*kv),
        _ => None,
    };
    Some(SnapshotAttestation {
        snapshot_id: SnapshotId::new(sid),
        subject_kind: kind,
        subject_id: sub_id,
        merkle_root: root,
        key_version,
    })
}

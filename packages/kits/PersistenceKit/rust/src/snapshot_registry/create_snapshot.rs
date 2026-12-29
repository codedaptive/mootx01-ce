//! create_snapshot: records a snapshot's registry row and its attestation rows.

use super::{SnapshotAttestation, SnapshotId, SnapshotRecord, SNAPSHOT_ATTESTATIONS_TABLE, SNAPSHOT_REGISTRY_TABLE};
use crate::error::StorageResult;
use crate::row_store::RowStore;
use crate::types::TypedValue;
use std::collections::BTreeMap;
use substrate_types::epoch_millis::epoch_millis_from_secs;
use substrate_types::hlc::HLC;

/// Create a new snapshot: mint a SnapshotId, record the current HLC,
/// and write attestation rows for each supplied root.
///
/// `created_at` is epoch seconds. The registry row stores it as epoch
/// milliseconds; the returned record carries the caller's seconds.
pub fn create_snapshot(
    row_store: &dyn RowStore,
    hlc: HLC,
    label: Option<&str>,
    created_at: i64,
    attestations: &[SnapshotAttestation],
) -> StorageResult<SnapshotRecord> {
    let id = SnapshotId::mint();

    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("snapshot_id".to_string(), TypedValue::Text(id.raw_value.clone()));
    values.insert("hlc".to_string(), TypedValue::Hlc(hlc));
    values.insert("physical_time".to_string(), TypedValue::Int(hlc.physical_time));
    values.insert("logical_count".to_string(), TypedValue::Int(i64::from(hlc.logical_count)));
    values.insert("node_id".to_string(), TypedValue::Int(i64::from(hlc.node_id)));
    values.insert(
        "label".to_string(),
        label.map(|l| TypedValue::Text(l.to_string())).unwrap_or(TypedValue::Null),
    );
    // A TypedValue::Timestamp is epoch milliseconds (PersistenceKit SPEC), so
    // the backends render the real instant: SQLite text for 1_700_000_000 s
    // is 2023-11-14T22:13:20.000Z, the same text Swift writes.
    values.insert(
        "created_at".to_string(),
        TypedValue::Timestamp(epoch_millis_from_secs(created_at as f64)),
    );

    row_store.insert(SNAPSHOT_REGISTRY_TABLE, values)?;

    for att in attestations {
        let att_with_id = SnapshotAttestation {
            snapshot_id: id.clone(),
            subject_kind: att.subject_kind.clone(),
            subject_id: att.subject_id.clone(),
            merkle_root: att.merkle_root.clone(),
            key_version: att.key_version,
        };
        insert_attestation(row_store, &att_with_id)?;
    }

    Ok(SnapshotRecord {
        snapshot_id: id,
        hlc,
        label: label.map(|l| l.to_string()),
        created_at,
    })
}

fn insert_attestation(
    row_store: &dyn RowStore,
    attestation: &SnapshotAttestation,
) -> StorageResult<()> {
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert(
        "snapshot_id".to_string(),
        TypedValue::Text(attestation.snapshot_id.raw_value.clone()),
    );
    values.insert(
        "subject_kind".to_string(),
        TypedValue::Text(attestation.subject_kind.clone()),
    );
    values.insert(
        "subject_id".to_string(),
        TypedValue::Text(attestation.subject_id.clone()),
    );
    values.insert(
        "merkle_root".to_string(),
        TypedValue::Text(attestation.merkle_root.clone()),
    );
    values.insert(
        "key_version".to_string(),
        attestation
            .key_version
            .map(TypedValue::Int)
            .unwrap_or(TypedValue::Null),
    );
    row_store.insert(SNAPSHOT_ATTESTATIONS_TABLE, values)?;
    Ok(())
}

//! snapshot_source: the source rows, audit events and blobs captured before the destination write.

use super::ReplicationError;
use crate::audit_log::AuditEvent;
use crate::schema::SchemaDeclaration;
use crate::storage::Storage;
use crate::types::TypedValue;
use std::collections::BTreeMap;

// MARK: - Source snapshot helper

/// Intermediate payload holding source data captured before the destination
/// transaction opens.
pub(super) struct ReplicationPayload {
    /// Per-table snapshots. Generated columns have been filtered from each row's
    /// values; the destination backend recomputes them from the base columns.
    pub(super) table_snapshots: Vec<TableSnapshot>,
    /// All audit events from _storagekit_audit (via AuditLog::iterate).
    pub(super) audit_events: Vec<AuditEvent>,
    /// All blob (key, bytes) pairs from the source's _storagekit_blobs store.
    /// Keys are sorted for deterministic ordering across runs.
    /// Captured before the destination transaction opens so snapshot I/O
    /// does not inflate transaction duration.
    pub(super) blobs: Vec<(String, Vec<u8>)>,
}

pub(super) struct TableSnapshot {
    pub(super) table_name: String,
    /// The table's declared primaryKey — used as the conflict_columns for upsert.
    pub(super) primary_key: Vec<String>,
    /// Rows with generated columns filtered out.
    pub(super) rows: Vec<BTreeMap<String, TypedValue>>,
}

pub(super) fn snapshot_source(
    source: &dyn Storage,
    schema: &SchemaDeclaration,
) -> Result<ReplicationPayload, ReplicationError> {
    let row_store = source.row_store();
    let audit_log = source.audit_log();
    let blob_store = source.blob_store();

    let mut table_snapshots: Vec<TableSnapshot> = Vec::new();

    for table in &schema.tables {
        // Collect generated column names so we can filter them out before upsert.
        let generated_names: std::collections::BTreeSet<String> = table
            .generated_columns
            .iter()
            .map(|g| g.name.clone())
            .collect();

        // Query all rows (nil predicate = all rows, including tombstoned).
        let rows = row_store
            .query(&table.name, None, &[], None, None)
            .map_err(ReplicationError::from)?;

        // Filter generated columns from each row.
        let filtered: Vec<BTreeMap<String, TypedValue>> = rows
            .into_iter()
            .map(|row| {
                row.values
                    .into_iter()
                    .filter(|(k, _)| !generated_names.contains(k))
                    .collect()
            })
            .collect();

        table_snapshots.push(TableSnapshot {
            table_name: table.name.clone(),
            primary_key: table.primary_key.clone(),
            rows: filtered,
        });
    }

    // Audit snapshot: _storagekit_audit is NOT in schema.tables.
    // usize::MAX as the Rust equivalent of Int.max (iterate all events).
    let audit_events = audit_log
        .iterate(None, None, usize::MAX)
        .map_err(ReplicationError::from)?;

    // Blob snapshot: enumerate all keys, then read each blob.
    //
    // TOCTOU race: a concurrent delete between list_keys() and get() can make
    // a key disappear. We treat this as a transient failure — fail-loud.
    // The destination must never receive a partial blob set.
    // An empty Vec<u8> (zero-byte blob) is valid and is preserved correctly.
    let mut blob_keys = blob_store
        .list_keys()
        .map_err(ReplicationError::from)?;
    blob_keys.sort(); // deterministic ordering
    let mut blobs: Vec<(String, Vec<u8>)> = Vec::with_capacity(blob_keys.len());
    for key in blob_keys {
        let bytes = blob_store
            .get(&key)
            .map_err(ReplicationError::from)?
            .ok_or_else(|| ReplicationError::StorageFailure {
                detail: format!(
                    "blob key '{}' was present in list_keys() but absent in get() — \
                     concurrent delete during snapshot; retry the flush",
                    key
                ),
            })?;
        blobs.push((key, bytes));
    }

    Ok(ReplicationPayload {
        table_snapshots,
        audit_events,
        blobs,
    })
}

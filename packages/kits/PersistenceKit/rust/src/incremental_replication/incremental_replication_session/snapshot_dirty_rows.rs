//! IncrementalReplicationSession::snapshot_dirty_rows, kept whole: one function that reads top to bottom as the source read.

use super::IncrementalReplicationSession;
use crate::incremental_replication::extract_pk_values::extract_pk_values;
use crate::incremental_replication::incremental_payload::IncrementalPayload;
use crate::incremental_replication::pk_predicate::pk_predicate;
use crate::incremental_replication::row_op::RowOp;
use crate::incremental_replication::table_rescan::TableRescan;
use crate::incremental_replication::DirtyKey;
use crate::replication::{ReplicationCursor, ReplicationError};
use crate::storage::Storage;
use crate::types::TypedValue;
use std::collections::{BTreeMap, BTreeSet};

impl IncrementalReplicationSession {
    // MARK: - Dirty-row snapshot

    /// Snapshot dirty rows from source before opening the destination transaction.
    /// Errors during read surface immediately (fail-loud) — no row is skipped.
    ///
    /// - `rescan_tables`: Tables to read in FULL because a change on them could
    ///   not be attributed to a row. Every source row is staged for upsert and
    ///   the table's source primary-key set is captured so the caller can delete
    ///   destination rows the source no longer has.
    /// - `copy_audit_events`: `false` for an incomplete cycle. Audit events and
    ///   the watermark move together: copying events for a cycle whose watermark
    ///   is held back would re-copy the same events on the next run, so an
    ///   incomplete cycle copies none.
    pub(super) fn snapshot_dirty_rows(
        &self,
        source: &dyn Storage,
        dirty_keys: &[DirtyKey],
        rescan_tables: &[String],
        table_index: &BTreeMap<&str, &crate::schema::TableDeclaration>,
        from_cursor: &ReplicationCursor,
        copy_audit_events: bool,
    ) -> Result<IncrementalPayload, ReplicationError> {
        let row_store = source.row_store();
        let audit_log = source.audit_log();
        let mut row_ops: Vec<RowOp> = Vec::new();
        let mut table_rescans: Vec<TableRescan> = Vec::new();

        // Whole-table re-scan first, so per-key work on the same table can be
        // skipped below: a table being read in full already covers every row in
        // it, and re-querying those rows one at a time would be pure waste.
        let rescan_set: BTreeSet<&str> = rescan_tables.iter().map(|t| t.as_str()).collect();
        for table in rescan_tables {
            let table_decl = match table_index.get(table.as_str()) {
                Some(t) => t,
                None => continue, // Table left the schema; nothing to reconcile against.
            };
            let generated_names: BTreeSet<String> = table_decl
                .generated_columns
                .iter()
                .map(|g| g.name.clone())
                .collect();

            // Unbounded read: correctness first. A value-less change names no
            // row, so the only sound lower bound on what to re-read is the whole
            // table. This is why `IncrementalSyncOutcome::rescanned_tables`
            // reports which tables paid that cost.
            let source_rows = row_store
                .query(table, None, &[], None, None)
                .map_err(ReplicationError::from)?;

            let mut source_pk_encodings: BTreeSet<String> = BTreeSet::new();
            for row in &source_rows {
                let pk_values = extract_pk_values(&row.values, &table_decl.primary_key)
                    .ok_or_else(|| {
                        // A source row missing a declared PK column would make
                        // the reconciliation set incomplete, and an incomplete
                        // source set deletes destination rows that should have
                        // survived.
                        ReplicationError::StorageFailure {
                            detail: format!(
                                "incremental re-scan of '{}': source row is missing a \
                                 primary-key column; the re-scan set would be incomplete",
                                table
                            ),
                        }
                    })?;
                source_pk_encodings
                    .insert(DirtyKey::new(table.clone(), pk_values).pk_encoded);
                let filtered: BTreeMap<String, TypedValue> = row
                    .values
                    .iter()
                    .filter(|(k, _)| !generated_names.contains(*k))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                row_ops.push(RowOp::Upsert {
                    table: table.clone(),
                    primary_key: table_decl.primary_key.clone(),
                    values: filtered,
                });
            }
            table_rescans.push(TableRescan {
                table: table.clone(),
                primary_key: table_decl.primary_key.clone(),
                source_pk_encodings,
            });
        }

        for key in dirty_keys {
            if rescan_set.contains(key.table.as_str()) {
                continue; // Already covered by the whole-table re-scan above.
            }
            let table_decl = match table_index.get(key.table.as_str()) {
                Some(t) => t,
                None => continue, // Table not in schema.
            };
            let generated_names: BTreeSet<String> = table_decl
                .generated_columns
                .iter()
                .map(|g| g.name.clone())
                .collect();

            let predicate = pk_predicate(&key.pk_values, &key.table);

            // Query the source for this specific row. StorageError (including
            // corruptStoredValue) surfaces immediately — fail-loud.
            let rows = row_store
                .query(&key.table, Some(&predicate), &[], None, None)
                .map_err(ReplicationError::from)?;

            if rows.is_empty() {
                // Row was deleted in source between observer event and re-scan.
                // Issue a delete on the destination.
                row_ops.push(RowOp::Delete {
                    table: key.table.clone(),
                    predicate,
                });
            } else {
                // Filter generated columns before staging for upsert.
                let filtered: BTreeMap<String, TypedValue> = rows[0]
                    .values
                    .iter()
                    .filter(|(k, _)| !generated_names.contains(*k))
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect();
                row_ops.push(RowOp::Upsert {
                    table: key.table.clone(),
                    primary_key: table_decl.primary_key.clone(),
                    values: filtered,
                });
            }
        }

        // Audit events after the previous watermark. iterate(after=watermark) is an
        // exclusive lower bound (HLC > watermark): events at or before the watermark
        // were already delivered in a previous sync run. The watermark is passed
        // directly; HLC is Copy.
        //
        // An incomplete cycle copies none: its watermark stays where it was, so
        // copying events now would append them again on the next run.
        let audit_events = if copy_audit_events {
            audit_log
                .iterate(from_cursor.hlc_watermark, None, usize::MAX)
                .map_err(ReplicationError::from)?
        } else {
            Vec::new()
        };

        Ok(IncrementalPayload {
            row_ops,
            table_rescans,
            audit_events,
        })
    }
}

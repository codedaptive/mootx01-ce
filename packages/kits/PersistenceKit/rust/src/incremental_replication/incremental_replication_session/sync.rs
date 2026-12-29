//! IncrementalReplicationSession::sync, kept whole: one function that reads top to bottom as the sync cycle.

use super::IncrementalReplicationSession;
use crate::incremental_replication::extract_pk_values::extract_pk_values;
use crate::incremental_replication::pk_predicate::pk_predicate;
use crate::incremental_replication::row_op::RowOp;
use crate::incremental_replication::{DirtyKey, IncrementalSyncOutcome};
use crate::observer::BlobEvent;
// StorageError is named by full path where it is built; storage errors reach
// the caller through ReplicationError::from.
use crate::replication::{ReplicationCursor, ReplicationError};
use crate::storage::{IsolationLevel, Storage};
use crate::types::TypedValue;
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;

impl IncrementalReplicationSession {
    // MARK: - Sync

    /// Replicate all dirty rows to `destination`.
    ///
    /// Drains the observer channels, then drains the dirty-set, reads each
    /// dirty row from `source`, and upserts (or deletes) it into `destination`
    /// inside a single serializable transaction.
    ///
    /// FAIL-LOUD: if any dirty row read encounters a StorageError (including
    /// corruptStoredValue), the error is wrapped in `ReplicationError::StorageFailure`
    /// and returned immediately. The destination transaction rolls back, leaving
    /// it in its last clean state. No partial state is committed.
    ///
    /// RETRY-PRESERVATION: if sync returns an error after the dirty-set is drained,
    /// the drained keys are restored before the error is returned. A subsequent
    /// retry will re-attempt the same rows. Keys dirtied DURING the failed run are
    /// preserved alongside the restored keys (union, no overwrite of newer dirt for
    /// the same row). This ensures no row silently escapes replication after a
    /// transient failure or a corrupt-value abort.
    ///
    /// DETERMINISTIC ORDERING: dirty keys are sorted (table, pk_encoded) before
    /// processing, producing the same upsert order for the same dirty-set across runs.
    ///
    /// AUDIT EVENTS: only events with HLC strictly after `from_cursor.hlc_watermark`
    /// are copied (`audit_log.iterate(after=watermark)` — exclusive lower bound).
    /// An INCOMPLETE cycle copies none at all (see WATERMARK CONTRACT in incremental_replication.rs).
    ///
    /// TABLE-GRANULARITY DIRT: a change that arrived without primary-key values
    /// marks its whole table for re-scan (see `DirtySet::accumulate`). Every
    /// source row in such a table is upserted, and every destination row whose
    /// primary key is absent from the source is deleted. That deletion pass is
    /// what carries a value-less delete — an expunge, a tombstone, an erasure —
    /// across to the replica.
    ///
    /// WATERMARK: advances only for a cycle that resolved every change it
    /// observed. If any observed change was unresolvable, no audit events are
    /// copied and the returned cursor carries `from_cursor`'s watermark
    /// unchanged, so the next cycle re-reads the same range. Row work that
    /// could be resolved still propagates.
    ///
    /// - `source`: Source storage to read dirty rows from.
    /// - `destination`: Storage to write dirty rows to.
    /// - `from_cursor`: Watermark from the previous sync run. Pass a zero-watermark
    ///   cursor for the first incremental sync.
    /// - Returns: An `IncrementalSyncOutcome` carrying the cursor to persist and
    ///   this cycle's resolution report.
    pub fn sync(
        &self,
        source: &dyn Storage,
        destination: &dyn Storage,
        from_cursor: ReplicationCursor,
    ) -> Result<IncrementalSyncOutcome, ReplicationError> {
        // Schema gate: both backends must be at the same per-kit schema version.
        let src_version = source
            .current_schema_version_for(&self.schema.kit_id)
            .map_err(ReplicationError::from)?;
        let dst_version = destination
            .current_schema_version_for(&self.schema.kit_id)
            .map_err(ReplicationError::from)?;
        if src_version != dst_version || src_version != self.schema.version {
            return Err(ReplicationError::SchemaMismatch {
                source_version: src_version,
                destination_version: dst_version,
                kit_id: self.schema.kit_id.clone(),
            });
        }

        // Pull pending observer messages into the dirty-set and blob accumulator.
        self.drain_channels();
        self.drain_blob_channel();

        // Drain the dirty-set and blob accumulator. Sorted for deterministic ordering.
        // RETRY-PRESERVATION: we capture the drained keys before any fallible work.
        // Both dirty_keys and dirty_blobs are restored on every error path so the
        // next retry re-attempts the same rows and blobs.
        let drained = self.dirty_set.drain();
        let dirty_keys = &drained.keys;
        let dirty_blobs = self.blob_dirty.drain();

        // The early return fires ONLY when nothing at all was observed. It may
        // never stand in for "changes were observed but could not be keyed":
        // that equivalence is what would make a deletions-only cycle
        // indistinguishable from an idle one.
        if drained.is_empty() && dirty_blobs.is_empty() {
            return Ok(IncrementalSyncOutcome {
                cursor: from_cursor,
                rescanned_tables: Vec::new(),
                unresolved_tables: Vec::new(),
            });
        }

        // A cycle is complete when every observed change resolved to either a
        // named row or a re-scannable table. Unresolvable changes withhold the
        // watermark (see WATERMARK CONTRACT in incremental_replication.rs).
        let cycle_resolved = drained.unresolvable_tables.is_empty();

        // Build a per-table index for PK columns and generated column names.
        let table_index: BTreeMap<&str, &crate::schema::TableDeclaration> = self
            .schema
            .tables
            .iter()
            .map(|t| (t.name.as_str(), t))
            .collect();

        // Snapshot dirty rows from source BEFORE opening the destination transaction.
        // On error: restore drained keys (and blobs) before propagating so retry sees them.
        let payload = self
            .snapshot_dirty_rows(
                source,
                dirty_keys,
                &drained.rescan_tables,
                &table_index,
                &from_cursor,
                cycle_resolved,
            )
            .map_err(|e| {
                self.dirty_set.restore(&drained);
                self.blob_dirty.restore(&dirty_blobs);
                e
            })?;

        // Write destination inside a serializable transaction.
        let mut rows_written: usize = 0;
        let mut deletes_written: usize = 0;
        let mut audit_events_written: usize = 0;
        let mut blobs_written: usize = 0;
        let mut max_hlc: Option<HLC> = from_cursor.hlc_watermark;

        let payload_ref = &payload;
        let dirty_blobs_ref = &dirty_blobs;
        let rows_written_ref = &mut rows_written;
        let deletes_written_ref = &mut deletes_written;
        let audit_events_written_ref = &mut audit_events_written;
        let blobs_written_ref = &mut blobs_written;
        let max_hlc_ref = &mut max_hlc;

        // On transaction error: restore drained keys AND blob ops so retry re-attempts them.
        destination
            .transaction(IsolationLevel::Serializable, &mut |txn| {
                let row_store = txn.row_store();
                let audit_log = txn.audit_log();
                let blob_store = txn.blob_store();

                // 1. Reconcile every wholly-dirty table: delete destination
                // rows whose primary key is absent from the source. This is the
                // half a value-less change cannot express — which rows went
                // away. Without it an expunge, tombstone, or erasure would leave
                // the removed content live at the destination.
                //
                // Same rule the full-snapshot path applies to blobs
                // keys the destination holds and the source
                // does not are divergence.
                //
                // ORDER IS DELIBERATE: this pass runs BEFORE the upserts in
                // step 2.
                //
                // Both sides are encoded through DirtyKey, but they are READ
                // through different decoders — the source via
                // `source.row_store()`, the destination via `txn.row_store()` —
                // and those coincide only when both ends are the same backend
                // type. The decoders in this repo do agree for the primary-key
                // column types the tests cover (SQLite→InMemory is verified), so this ordering is not
                // fixing an observed bug. It
                // removes the DEPENDENCE on that agreement, which nothing
                // enforces.
                //
                // Why the order decides the blast radius: if a future backend
                // pair ever decoded a PK value into a different TypedValue
                // variant, every destination row would look absent from the
                // source. Deleting first makes that delete-then-reinsert churn
                // and the destination still ends up matching the source exactly.
                // Deleting AFTER the upserts would instead delete the rows just
                // written and leave the table empty. Correct under both
                // agreement and divergence is worth more than correct under
                // agreement alone.
                for rescan in &payload_ref.table_rescans {
                    let destination_rows =
                        row_store.query(&rescan.table, None, &[], None, None)?;
                    for row in &destination_rows {
                        let pk_values = extract_pk_values(&row.values, &rescan.primary_key)
                            .ok_or_else(|| {
                                // A destination row missing a declared PK column
                                // cannot be compared, and guessing would risk
                                // deleting a row the source still holds. Fail
                                // loud (§15).
                                crate::error::StorageError::BackendError {
                                    underlying: format!(
                                        "incremental re-scan of '{}': destination row is missing \
                                         a primary-key column; cannot reconcile against the source",
                                        rescan.table
                                    ),
                                }
                            })?;
                        let encoded =
                            DirtyKey::new(rescan.table.clone(), pk_values.clone()).pk_encoded;
                        if rescan.source_pk_encodings.contains(&encoded) {
                            continue;
                        }
                        // Note: on an append-only table the backend rejects
                        // DELETE by contract and this fails. That is unreachable
                        // in practice — an append-only table also rejects the
                        // UPDATE and DELETE that are the only sources of
                        // value-less changes — and a loud failure is the right
                        // answer if it ever is reached. A silent skip here would
                        // be exactly the quiet exemption this session exists to
                        // remove.
                        let predicate = pk_predicate(&pk_values, &rescan.table);
                        row_store.delete(&rescan.table, &predicate)?;
                        *deletes_written_ref += 1;
                    }
                }

                // 2. Row upserts and per-key deletes.
                for op in &payload_ref.row_ops {
                    match op {
                        RowOp::Upsert { table, primary_key, values } => {
                            // Track HLC values from row columns for watermark.
                            for value in values.values() {
                                if let TypedValue::Hlc(h) = value {
                                    match *max_hlc_ref {
                                        None => *max_hlc_ref = Some(*h),
                                        Some(ref current) if h > current => {
                                            *max_hlc_ref = Some(*h)
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            row_store.upsert(table, values.clone(), primary_key)?;
                            *rows_written_ref += 1;
                        }
                        RowOp::Delete { table, predicate } => {
                            row_store.delete(table, predicate)?;
                            *deletes_written_ref += 1;
                        }
                    }
                }

                // 3. Audit events after the previous watermark.
                if !payload_ref.audit_events.is_empty() {
                    audit_log.append_batch(payload_ref.audit_events.clone())?;
                    *audit_events_written_ref = payload_ref.audit_events.len();
                    for event in &payload_ref.audit_events {
                        match *max_hlc_ref {
                            None => *max_hlc_ref = Some(event.hlc),
                            Some(ref current) if &event.hlc > current => {
                                *max_hlc_ref = Some(event.hlc)
                            }
                            _ => {}
                        }
                    }
                }

                // 4. Blob ops from the BlobDirtyAccumulator.
                // Put: write the captured bytes to the destination (fail-loud if bytes
                // are None — that would be a programmer error, not a runtime condition,
                // since accumulate always stores bytes for Put events).
                // Delete: remove the blob from the destination.
                for (key, entry) in dirty_blobs_ref {
                    match entry.event {
                        BlobEvent::Put => {
                            let bytes = entry.bytes.as_deref().ok_or_else(|| {
                                // BlobDirtyAccumulator invariant: a Put entry always
                                // carries bytes. A None here indicates a corrupt
                                // in-memory accumulator state.
                                crate::error::StorageError::BackendError {
                                    underlying: format!(
                                        "BlobDirtyAccumulator Put for key '{}' has no bytes",
                                        key
                                    ),
                                }
                            })?;
                            blob_store.put(key, bytes)?;
                            *blobs_written_ref += 1;
                        }
                        BlobEvent::Delete => {
                            blob_store.delete(key)?;
                            *blobs_written_ref += 1;
                        }
                    }
                }

                Ok(())
            })
            .map_err(|e| {
                // Transaction rolled back — restore drained keys AND blob ops so
                // retry re-attempts all of them.
                self.dirty_set.restore(&drained);
                self.blob_dirty.restore(&dirty_blobs);
                ReplicationError::from(e)
            })?;

        // WATERMARK GATE: an incomplete cycle keeps the incoming watermark.
        // `max_hlc` starts at `from_cursor.hlc_watermark` and only ever grows,
        // so pinning it back here is the whole of the gate.
        let watermark = if cycle_resolved {
            max_hlc
        } else {
            from_cursor.hlc_watermark
        };

        Ok(IncrementalSyncOutcome {
            cursor: ReplicationCursor {
                hlc_watermark: watermark,
                rows_written: rows_written + deletes_written,
                audit_events_written,
                blobs_written,
            },
            rescanned_tables: drained.rescan_tables.clone(),
            unresolved_tables: drained.unresolvable_tables.clone(),
        })
    }
}

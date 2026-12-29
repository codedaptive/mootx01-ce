//! replicate_full: the schema gate, source snapshot and serializable destination write.

use super::snapshot_source::snapshot_source;
use super::{ReplicationCursor, ReplicationError};
use crate::error::StorageResult;
use crate::schema::SchemaDeclaration;
use crate::storage::{IsolationLevel, Storage};
use crate::types::TypedValue;
use substrate_types::hlc::HLC;

// MARK: - Full-snapshot implementation

pub(super) fn replicate_full(
    source: &dyn Storage,
    destination: &dyn Storage,
    schema: &SchemaDeclaration,
) -> Result<ReplicationCursor, ReplicationError> {

    // ── Step 1: Schema gate ────────────────────────────────────────
    // Both backends must be at the same per-kit schema version. We check
    // per-kit versions (not the global maximum) so that a multi-kit estate
    // gated on one kit's version does not accidentally clear when another
    // kit's migrations advanced the global counter.
    let src_version = source
        .current_schema_version_for(&schema.kit_id)
        .map_err(ReplicationError::from)?;
    let dst_version = destination
        .current_schema_version_for(&schema.kit_id)
        .map_err(ReplicationError::from)?;

    if src_version != dst_version || src_version != schema.version {
        return Err(ReplicationError::SchemaMismatch {
            source_version: src_version,
            destination_version: dst_version,
            kit_id: schema.kit_id.clone(),
        });
    }

    // ── Step 2: Snapshot source data ──────────────────────────────
    // All source reads happen before the destination transaction opens
    // to avoid holding the destination transaction open during slow I/O.
    let payload = snapshot_source(source, schema)?;

    // ── Step 3: Write destination inside a serializable transaction ─
    // The transaction block must return `StorageResult<()>` (Rust's
    // object-safe constraint). Results are captured via mutable references
    // through the closure environment.
    let mut rows_written: usize = 0;
    let mut audit_events_written: usize = 0;
    let mut blobs_written: usize = 0;
    let mut max_hlc: Option<HLC> = None;

    let payload_ref = &payload;
    let rows_written_ref = &mut rows_written;
    let audit_events_written_ref = &mut audit_events_written;
    let blobs_written_ref = &mut blobs_written;
    let max_hlc_ref = &mut max_hlc;

    destination
        .transaction(
            IsolationLevel::Serializable,
            &mut |txn| -> StorageResult<()> {
                let row_store = txn.row_store();
                let audit_log = txn.audit_log();
                let blob_store = txn.blob_store();

                // 3a. Row copy: upsert each table's snapshot.
                for snapshot in &payload_ref.table_snapshots {
                    for row_values in &snapshot.rows {
                        // Track HLC values from row columns for watermark.
                        for value in row_values.values() {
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

                        row_store.upsert(
                            &snapshot.table_name,
                            row_values.clone(),
                            &snapshot.primary_key,
                        )?;
                        *rows_written_ref += 1;
                    }
                }

                // 3b. Audit copy: append all events idempotently.
                if !payload_ref.audit_events.is_empty() {
                    audit_log.append_batch(payload_ref.audit_events.clone())?;
                    *audit_events_written_ref = payload_ref.audit_events.len();

                    // Track HLC from audit events for watermark.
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

                // 3c. Blob copy: write every blob from the snapshot into the
                // destination. put() overwrites any existing key with identical
                // bytes; a repeated full flush does not create new blob keys but
                // blobs_written increments for every put. Empty blobs (zero bytes)
                // are written correctly.
                for (key, bytes) in &payload_ref.blobs {
                    blob_store.put(key, bytes)?;
                    *blobs_written_ref += 1;
                }

                Ok(())
            },
        )
        .map_err(ReplicationError::from)?;

    Ok(ReplicationCursor {
        hlc_watermark: max_hlc,
        rows_written,
        audit_events_written,
        blobs_written,
    })
}

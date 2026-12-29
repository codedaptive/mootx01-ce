use super::*;

// ─── _fed_pending_skew helpers ──────────────────────────────────────

/// Replay the `_fed_pending_skew` entries whose schema version matches
/// `manifest`, through `apply_record`, and remove the ones that settled: an
/// applied record, or a record the storage refused (`ApplyFailure::Refused`,
/// a `ConstraintViolation`), tombstone or upsert, on any table. A refusal gives
/// the same answer on every enable, so keeping the record would only keep its
/// values on disk until eviction. Any other failure stays queued for the next
/// enable (ruling R-7).
/// Called by `enable` before the observers start, so the writes cannot
/// re-enter the outbox. An unreadable queue is an error, which fails `enable`
/// and leaves every held record queued.
pub(super) fn fed_skew_replay(manifest: &SyncManifest, storage: &Arc<dyn Storage>) -> SyncResult<()> {
    let row_store = storage.row_store();
    let ready = fed_skew_drain_ready(&row_store, manifest.schema_version)?;
    if ready.is_empty() { return Ok(()); }
    let mut settled: Vec<Uuid> = Vec::new();
    for (entry_id, record) in &ready {
        let Some(synced_table) = manifest.table_named(&record.table) else { continue };
        if synced_table.direction == SyncDirection::PushOnly { continue }
        match apply_record(record, synced_table, storage) {
            Ok(()) | Err(ApplyFailure::Refused) => settled.push(*entry_id),
            Err(ApplyFailure::Failed) => {}
        }
    }
    let _ = fed_skew_delete_applied(&row_store, &settled);
    Ok(())
}

/// Fetch all entries from `_fed_pending_skew` whose `schema_version` equals
/// `current_version`. Does NOT delete the entries: the caller passes to
/// `fed_skew_delete_applied` the IDs of entries that applied, or that the
/// storage refused (`ApplyFailure::Refused`); any other failure stays queued.
///
/// Entries with corrupt payloads are silently skipped (the entry remains in
/// the table for the next enable() attempt). A failed query is an error, not
/// an empty queue.
fn fed_skew_drain_ready(
    row_store: &Arc<dyn RowStore>,
    current_version: i32,
) -> SyncResult<Vec<(Uuid, SyncRecord)>> {
    let predicate = StoragePredicate::Eq(
        Column::new(FED_PENDING_SKEW_TABLE.to_string(), "schema_version".to_string()),
        TypedValue::Int(current_version as i64),
    );
    let rows = row_store
        .query(FED_PENDING_SKEW_TABLE, Some(&predicate), &[], None, None)
        .map_err(|e| SyncError::TransportFailure { detail: format!("read _fed_pending_skew: {}", e) })?;
    let mut result = Vec::new();
    for row in rows {
        let id = match row.get("id") {
            Some(TypedValue::Uuid(u)) => *u,
            _ => continue,
        };
        let payload = match row.get("payload") {
            Some(TypedValue::Blob(b)) => b.clone(),
            _ => continue,
        };
        let record: SyncRecord = match serde_json::from_slice(&payload) {
            Ok(r) => r,
            Err(_) => continue,  // corrupt payload: skip, leave for next enable()
        };
        result.push((id, record));
    }
    Ok(result)
}

/// Delete entries with the given IDs from `_fed_pending_skew`.
///
/// Called with the IDs of replayed entries that `apply_record` applied, or
/// that the storage refused (`ApplyFailure::Refused`, a `ConstraintViolation`);
/// an entry whose apply failed for any other reason is not passed and stays
/// queued. Uses `delete` (not `delete_sync`) because `_fed_pending_skew` is a
/// federation metadata table, not an application table observed by the outbox
/// worker.
fn fed_skew_delete_applied(
    row_store: &Arc<dyn RowStore>,
    ids: &[Uuid],
) {
    if ids.is_empty() {
        return;
    }
    let id_values: Vec<TypedValue> = ids.iter().map(|u| TypedValue::Uuid(*u)).collect();
    let predicate = StoragePredicate::In(
        Column::new(FED_PENDING_SKEW_TABLE.to_string(), "id".to_string()),
        id_values,
    );
    let _ = row_store.delete(FED_PENDING_SKEW_TABLE, &predicate);
}

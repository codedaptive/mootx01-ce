use super::*;

/// Read the last-GC wall-clock ms from the GC sentinel row.
///
/// Returns 0 when no prior GC run has been recorded, so `(now_ms - 0)` is
/// always `>= TOMBSTONE_GC_INTERVAL_MS` for any reasonable `now_ms` (well
/// past the Unix epoch). A failed query is an error, not 0: an unreadable
/// sentinel does not prove a sweep is due.
pub(super) fn read_gc_sentinel_ms(row_store: &Arc<dyn RowStore>) -> SyncResult<i64> {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new(FED_SYNC_META_TABLE.to_string(), "table_name".to_string()),
            TypedValue::Text(GC_SENTINEL_TABLE_NAME.to_string()),
        ),
        StoragePredicate::Eq(
            Column::new(FED_SYNC_META_TABLE.to_string(), "primary_key".to_string()),
            TypedValue::Text(GC_SENTINEL_PRIMARY_KEY.to_string()),
        ),
    ]);
    let rows = row_store
        .query(FED_SYNC_META_TABLE, Some(&predicate), &[], None, None)
        .map_err(|e| SyncError::TransportFailure { detail: format!("read GC sentinel: {}", e) })?;
    let Some(row) = rows.into_iter().next() else {
        return Ok(0);
    };
    // The sentinel's wall-clock ms value is not a real HLC: it has no node or
    // logical identity. It is wrapped as a synthetic
    // `HLC { physical_time: ms, logical_count: 0, node_id: 0 }` and decoded
    // through the same `wire_bytes()` codec as every other row, so
    // `_fed_sync_meta` needs no extra column. Device HLCs use node ids 1 to 15
    // (see `FederationSyncEngine::new`), so node id 0 cannot collide with one.
    Ok(match row.get("sync_hlc_wire") {
        Some(TypedValue::Blob(wire)) => HLC::from_wire_bytes(wire).map(|h| h.physical_time).unwrap_or(0),
        _ => 0,
    })
}

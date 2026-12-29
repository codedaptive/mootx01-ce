use super::*;
use super::fed_skew_entry_id::fed_skew_entry_id;
use super::fed_skew_queue_cap::FED_SKEW_QUEUE_CAP;

/// Enqueue a SyncRecord in `_fed_pending_skew`.
///
/// Upserts the deterministic table/row/HLC entry id and the caller's `now_ms`
/// as ISO8601 `received_at`, without reading a clock or generating randomness.
/// Re-delivery updates the same entry, then `fed_skew_evict_if_needed` keeps
/// the table at or below `FED_SKEW_QUEUE_CAP`.
///
/// All side-table writes use the default `upsert` path (not `upsert_sync`)
/// because `_fed_pending_skew` is a federation metadata table, not an
/// application table observed by the outbox worker — no echo suppression needed.
pub(super) fn fed_skew_enqueue(
    row_store: &Arc<dyn RowStore>,
    record: &SyncRecord,
    now_ms: i64,
) -> Result<(), String> {
    let payload = serde_json::to_vec(record).map_err(|e| e.to_string())?;
    let id = fed_skew_entry_id(record);
    let received_at = iso8601_utc_from_secs(now_ms.div_euclid(1000));
    let mut values = BTreeMap::new();
    values.insert("id".to_string(),             TypedValue::Uuid(id));
    values.insert("table_name".to_string(),     TypedValue::Text(record.table.clone()));
    values.insert("row_key".to_string(),        TypedValue::Text(record.row_key.to_string()));
    values.insert("schema_version".to_string(), TypedValue::Int(record.schema_version as i64));
    values.insert("received_at".to_string(),    TypedValue::Text(received_at));
    values.insert("payload".to_string(),        TypedValue::Blob(payload));
    row_store
        .upsert(FED_PENDING_SKEW_TABLE, values, &["id".to_string()])
        .map_err(|e| e.to_string())?;
    let _ = fed_skew_evict_if_needed(row_store);
    Ok(())
}

/// Evict the oldest entries when `_fed_pending_skew` exceeds the cap.
///
/// Oldest is defined by `received_at` ascending (ISO8601 sorts chronologically),
/// then entry id ascending so equal-time entries are evicted reproducibly.
/// Best-effort: errors are silently ignored.
fn fed_skew_evict_if_needed(row_store: &Arc<dyn RowStore>) {
    let total = match row_store.count(FED_PENDING_SKEW_TABLE, None) {
        Ok(n) => n,
        Err(_) => return,
    };
    if total <= FED_SKEW_QUEUE_CAP {
        return;
    }
    let excess = total - FED_SKEW_QUEUE_CAP;
    // A pull stamps every hold with one instant; entry id breaks those ties.
    let order = [
        OrderClause::ascending(Column::new(FED_PENDING_SKEW_TABLE, "received_at")),
        OrderClause::ascending(Column::new(FED_PENDING_SKEW_TABLE, "id")),
    ];
    let oldest = match row_store.query(
        FED_PENDING_SKEW_TABLE,
        None,
        &order,
        Some(excess),
        None,
    ) {
        Ok(rows) => rows,
        Err(_) => return,
    };
    let ids: Vec<TypedValue> = oldest
        .iter()
        .filter_map(|row| row.get("id").cloned())
        .filter(|v| matches!(v, TypedValue::Uuid(_)))
        .collect();
    if ids.is_empty() {
        return;
    }
    let predicate = StoragePredicate::In(
        Column::new(FED_PENDING_SKEW_TABLE.to_string(), "id".to_string()),
        ids,
    );
    let _ = row_store.delete(FED_PENDING_SKEW_TABLE, &predicate);
}

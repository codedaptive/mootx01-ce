use super::*;

/// Read all pending outbox entries ordered by HLC ascending (oldest first
/// for chronological delivery ordering).
///
/// Does NOT delete the entries — they remain until `fed_outbox_confirm` is
/// called after successful relay delivery (retain-on-failure contract).
///
/// Ordering is done in Rust after decode, not with SQL `ORDER BY`. `hlc_wire`
/// starts with the little-endian physical time, and raw byte-lexicographic BLOB
/// comparison does not preserve numeric order for little-endian integers.
pub(super) fn fed_outbox_read_batch(
    row_store: &dyn RowStore,
    table: &str,
) -> Result<Vec<FedOutboxEntry>, String> {
    let rows = row_store.query(table, None, &[], None, None).map_err(|e| e.to_string())?;
    let mut entries = Vec::with_capacity(rows.len());
    for row in rows {
        let id = match row.get("id") { Some(TypedValue::Uuid(u)) => *u, _ => continue };
        let table_name = match row.get("table_name") { Some(TypedValue::Text(s)) => s.clone(), _ => continue };
        let row_key = match row.get("row_key") { Some(TypedValue::Text(s)) => s.clone(), _ => continue };
        let hlc_wire = match row.get("hlc_wire") { Some(TypedValue::Blob(b)) => b.clone(), _ => continue };
        let payload = match row.get("payload") { Some(TypedValue::Blob(b)) => b.clone(), _ => continue };
        let enqueued_at = match row.get("enqueued_at") { Some(TypedValue::Text(s)) => s.clone(), _ => continue };
        entries.push(FedOutboxEntry { id, table_name, row_key, hlc_wire, payload, enqueued_at });
    }
    let zero = HLC { physical_time: 0, logical_count: 0, node_id: 0 };
    entries.sort_by(|a, b| {
        let ha = HLC::from_wire_bytes(&a.hlc_wire).unwrap_or(zero);
        let hb = HLC::from_wire_bytes(&b.hlc_wire).unwrap_or(zero);
        ha.cmp(&hb)
    });
    Ok(entries)
}

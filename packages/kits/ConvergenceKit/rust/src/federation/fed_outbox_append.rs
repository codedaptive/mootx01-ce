use super::*;

/// Preserve every pending column's highest stamp while keeping the incoming body.
/// Undecodable payloads or an omitted map leave the incoming bytes unchanged.
fn coalesced_outbox_payload(existing: &[u8], incoming: &[u8]) -> Result<Vec<u8>, String> {
    let (existing, mut record) = match (
        serde_json::from_slice::<SyncRecord>(existing),
        serde_json::from_slice::<SyncRecord>(incoming),
    ) {
        (Ok(existing), Ok(record)) => (existing, record),
        _ => return Ok(incoming.to_vec()),
    };
    record.column_hlcs = match (&existing.column_hlcs, &record.column_hlcs) {
        (Some(existing), Some(incoming)) => Some(existing.merge(incoming)),
        _ => return Ok(incoming.to_vec()),
    };
    serde_json::to_vec(&record).map_err(|e| e.to_string())
}

/// Append `entry` to the `_fed_outbox` table with coalescing.
///
/// Production callers supply a row store from a serializable transaction, so
/// the fence check and append cannot straddle an erasure commit.
///
/// Coalescing rule (newest-wins by HLC): if an entry already exists for
/// the same (table_name, row_key) and its decoded HLC is strictly less than
/// `entry`'s, the existing entry is deleted and `entry` is inserted. When both
/// payloads decode as records with column-HLC maps, the incoming body keeps the
/// per-column maximum stamps from both maps. Otherwise its bytes stay unchanged.
/// If the existing entry's HLC is >= entry's, the append is a no-op
/// (stale write, preserve the newer existing entry).
pub(super) fn fed_outbox_append(
    row_store: &dyn RowStore,
    entry: &FedOutboxEntry,
    table: &str,
) -> Result<(), String> {
    if !read_fed_outbound_fences(row_store, &entry.table_name, &[entry.row_key.clone()])
        .map_err(|e| e.to_string())?.is_empty()
    {
        return Ok(());
    }
    let pred = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new(table.to_string(), "table_name".to_string()),
            TypedValue::Text(entry.table_name.clone()),
        ),
        StoragePredicate::Eq(
            Column::new(table.to_string(), "row_key".to_string()),
            TypedValue::Text(entry.row_key.clone()),
        ),
    ]);
    let existing = row_store.query(table, Some(&pred), &[], None, None).map_err(|e| e.to_string())?;
    let mut payload = entry.payload.clone();
    if let Some(row) = existing.into_iter().next() {
        if let Some(TypedValue::Blob(existing_wire)) = row.get("hlc_wire") {
            if let (Ok(existing_hlc), Ok(incoming_hlc)) =
                (HLC::from_wire_bytes(existing_wire), HLC::from_wire_bytes(&entry.hlc_wire))
            {
                if existing_hlc >= incoming_hlc {
                    // Existing entry is already newer-or-equal — skip (stale write).
                    return Ok(());
                }
                if let Some(TypedValue::Blob(existing_payload)) = row.get("payload") {
                    payload = coalesced_outbox_payload(existing_payload, &entry.payload)?;
                }
            }
        }
        // Replace the entry; undecodable local HLCs retain incoming bytes unchanged.
        if let Some(TypedValue::Uuid(old_id)) = row.get("id") {
            let del_pred = StoragePredicate::Eq(
                Column::new(table.to_string(), "id".to_string()),
                TypedValue::Uuid(*old_id),
            );
            row_store.delete(table, &del_pred).map_err(|e| e.to_string())?;
        }
    }
    // Insert the entry (no existing row, or stale row was deleted above).
    let mut values: BTreeMap<String, TypedValue> = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Uuid(entry.id));
    values.insert("table_name".to_string(), TypedValue::Text(entry.table_name.clone()));
    values.insert("row_key".to_string(), TypedValue::Text(entry.row_key.clone()));
    values.insert("hlc_wire".to_string(), TypedValue::Blob(entry.hlc_wire.clone()));
    values.insert("payload".to_string(), TypedValue::Blob(payload));
    values.insert("enqueued_at".to_string(), TypedValue::Text(entry.enqueued_at.clone()));
    row_store.insert(table, values).map_err(|e| e.to_string())?;
    Ok(())
}

use super::*;

/// Read the persisted sync HLC from `_fed_sync_meta` for a given (table, row_key).
///
/// The HLC lives in the side table, not in the application row. Returns the HLC
/// regardless of `is_deleted` status. Incoming writes (the `LastWriterWinsByHLC`
/// upsert and the tombstone-allowing `AppendOnly` insert) gate on it the same whether the
/// stamp is live or a tombstone; the `LastWriterWinsByHLC` delete arm drops an
/// older delete only under a live stamp, telling the two apart with
/// `read_fed_tombstone_hlc`. A failed query is an error, never `None`: reading it as "no HLC" would let
/// a stale write pass the LWW gate.
pub(super) fn read_fed_sync_hlc(
    row_store: &Arc<dyn RowStore>,
    table: &str,
    row_key: &uuid::Uuid,
) -> SyncResult<Option<HLC>> {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new(FED_SYNC_META_TABLE.to_string(), "table_name".to_string()),
            TypedValue::Text(table.to_string()),
        ),
        StoragePredicate::Eq(
            Column::new(FED_SYNC_META_TABLE.to_string(), "primary_key".to_string()),
            TypedValue::Text(row_key.to_string()),
        ),
    ]);
    let rows = row_store
        .query(FED_SYNC_META_TABLE, Some(&predicate), &[], None, None)
        .map_err(|e| SyncError::TransportFailure { detail: format!("read _fed_sync_meta: {}", e) })?;
    let Some(first) = rows.into_iter().next() else { return Ok(None) };
    // Full-width sync_hlc_wire. The legacy 40-bit-truncated sync_hlc column
    // is not read.
    Ok(match first.get("sync_hlc_wire") {
        Some(TypedValue::Blob(wire)) => HLC::from_wire_bytes(wire).ok(),
        _ => None,
    })
}

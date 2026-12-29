use super::*;

// ─── per-column HLC side table (_fed_sync_meta_cols) ──────────────────────────

/// Read the ColumnHLCMap for a given (table, row_key) from `_fed_sync_meta_cols`.
///
/// Returns all (column_name, col_hlc_wire) rows for the pair, decoded into a
/// ColumnHLCMap. Returns an empty map when no entries exist — first write
/// for this row under fieldLevelLWW (any incoming HLC wins).
///
/// Reads the full-width `col_hlc_wire` BLOB directly, not the legacy `col_hlc`
/// column, which truncates `physical_time` to 40 bits. A row written before the
/// v7 migration has `col_hlc_wire` NULL. The `Blob` match guard below skips it,
/// the same as a row never written under fieldLevelLWW. This is intentional and
/// self-healing.
///
/// A failed query is an error, never an empty map: an empty map lets any
/// tombstone win, so reading a failure as one would delete an edited row.
pub(super) fn read_fed_column_hlcs(
    row_store: &Arc<dyn RowStore>,
    table: &str,
    row_key: &uuid::Uuid,
) -> SyncResult<ColumnHLCMap> {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new(FED_SYNC_META_COLS_TABLE.to_string(), "table_name".to_string()),
            TypedValue::Text(table.to_string()),
        ),
        StoragePredicate::Eq(
            Column::new(FED_SYNC_META_COLS_TABLE.to_string(), "primary_key".to_string()),
            TypedValue::Text(row_key.to_string()),
        ),
    ]);
    let rows = row_store
        .query(FED_SYNC_META_COLS_TABLE, Some(&predicate), &[], None, None)
        .map_err(|e| SyncError::TransportFailure { detail: format!("read _fed_sync_meta_cols: {}", e) })?;
    let mut entries = BTreeMap::new();
    for row in rows {
        let Some(TypedValue::Text(col_name)) = row.get("column_name") else { continue };
        let Some(TypedValue::Blob(wire)) = row.get("col_hlc_wire") else { continue };
        let Ok(hlc) = HLC::from_wire_bytes(wire) else { continue };
        entries.insert(col_name.clone(), PackedHLC::from(hlc));
    }
    Ok(ColumnHLCMap { entries })
}

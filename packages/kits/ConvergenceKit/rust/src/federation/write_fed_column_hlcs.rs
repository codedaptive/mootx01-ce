use super::*;

/// Persist a ColumnHLCMap for a given (table, row_key) to `_fed_sync_meta_cols`.
///
/// Upserts one row per column using the three-column PK (table_name, primary_key,
/// column_name) on conflict. Existing entries for columns not in `map` are left
/// unchanged. Empty map is a no-op.
///
/// Writes the full-width `col_hlc_wire` BLOB directly, not `hlc.packed()`, which
/// truncates `physical_time` to 40 bits. The legacy `col_hlc` column is omitted
/// from `values`: it is NOT NULL with a SQL DEFAULT of 0, so the backend fills it
/// in on INSERT. On UPDATE (conflict) the existing `col_hlc` value, if any, is
/// left untouched, because upsert only SETs the columns present in `values`.
pub(super) fn write_fed_column_hlcs(
    row_store: &Arc<dyn RowStore>,
    table: &str,
    row_key: &uuid::Uuid,
    map: &ColumnHLCMap,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    if map.is_empty() {
        return Ok(());
    }
    for (col_name, &packed_hlc) in &map.entries {
        let hlc: HLC = packed_hlc.into();
        let mut values = BTreeMap::new();
        values.insert("table_name".to_string(),  TypedValue::Text(table.to_string()));
        values.insert("primary_key".to_string(), TypedValue::Text(row_key.to_string()));
        values.insert("column_name".to_string(), TypedValue::Text(col_name.clone()));
        values.insert("col_hlc_wire".to_string(), TypedValue::Blob(hlc.wire_bytes().to_vec()));
        row_store.upsert(
            FED_SYNC_META_COLS_TABLE,
            values,
            &[
                "table_name".to_string(),
                "primary_key".to_string(),
                "column_name".to_string(),
            ],
        )?;
    }
    Ok(())
}

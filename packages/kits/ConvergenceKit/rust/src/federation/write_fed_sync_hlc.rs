use super::*;

/// Persist the sync HLC in `_fed_sync_meta` after a successful upsert (is_deleted = 0).
pub(super) fn write_fed_sync_hlc(
    row_store: &Arc<dyn RowStore>,
    table: &str,
    row_key: &uuid::Uuid,
    hlc: HLC,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut values = BTreeMap::new();
    values.insert("table_name".to_string(), TypedValue::Text(table.to_string()));
    values.insert("primary_key".to_string(), TypedValue::Text(row_key.to_string()));
    values.insert("sync_hlc_wire".to_string(), TypedValue::Blob(hlc.wire_bytes().to_vec()));
    values.insert("schema_version".to_string(), TypedValue::Int(0));
    values.insert("kit_id".to_string(), TypedValue::Text(String::new()));
    values.insert("is_deleted".to_string(), TypedValue::Int(0));
    row_store.upsert(
        FED_SYNC_META_TABLE,
        values,
        &["table_name".to_string(), "primary_key".to_string()],
    )?;
    Ok(())
}

use super::*;

/// Write the last-GC wall-clock ms to the GC sentinel row.
///
/// The sentinel occupies `(table_name='_gc_state', primary_key='_tombstone_sweep')`
/// in `_fed_sync_meta`. See the comment in `read_gc_sentinel_ms`'s body for the synthetic
/// HLC wire shape (node_id: 0). This sentinel row
/// is never read as a tombstone gate; only `read_gc_sentinel_ms` reads it.
///
/// `is_deleted = 0` ensures the sentinel row is never swept by
/// `tombstone_compact`, which only queries `is_deleted = 1` rows.
pub(super) fn write_gc_sentinel_ms(row_store: &Arc<dyn RowStore>, ms: i64) {
    let mut values = BTreeMap::new();
    values.insert("table_name".to_string(), TypedValue::Text(GC_SENTINEL_TABLE_NAME.to_string()));
    values.insert("primary_key".to_string(), TypedValue::Text(GC_SENTINEL_PRIMARY_KEY.to_string()));
    let sentinel_hlc = HLC { physical_time: ms, logical_count: 0, node_id: 0 };
    values.insert("sync_hlc_wire".to_string(), TypedValue::Blob(sentinel_hlc.wire_bytes().to_vec()));
    values.insert("schema_version".to_string(), TypedValue::Int(0));
    values.insert("kit_id".to_string(), TypedValue::Text(String::new()));
    // is_deleted = 0: sentinel row MUST NOT be swept by tombstone_compact.
    values.insert("is_deleted".to_string(), TypedValue::Int(0));
    let _ = row_store.upsert(
        FED_SYNC_META_TABLE,
        values,
        &["table_name".to_string(), "primary_key".to_string()],
    );
}

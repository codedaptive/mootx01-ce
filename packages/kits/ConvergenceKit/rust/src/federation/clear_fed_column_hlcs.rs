use super::*;

/// Delete all per-column HLC entries for a given (table, row_key).
///
/// Errors propagate so recreation of an absent row can require this clear in
/// its apply transaction. Tombstone cleanup remains best-effort: the persisted
/// row-grain tombstone HLC still guards against stale resurrection.
pub(super) fn clear_fed_column_hlcs(
    row_store: &Arc<dyn RowStore>,
    table: &str,
    row_key: &uuid::Uuid,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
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
    row_store.delete(FED_SYNC_META_COLS_TABLE, &predicate)?;
    Ok(())
}

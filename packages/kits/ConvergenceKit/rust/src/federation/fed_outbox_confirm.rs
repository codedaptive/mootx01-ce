use super::*;

/// Delete outbox entries by UUID after successful relay delivery.
pub(super) fn fed_outbox_confirm(
    row_store: &dyn RowStore,
    ids: &[Uuid],
    table: &str,
) -> Result<(), String> {
    for id in ids {
        let pred = StoragePredicate::Eq(
            Column::new(table.to_string(), "id".to_string()),
            TypedValue::Uuid(*id),
        );
        row_store.delete(table, &pred).map_err(|e| e.to_string())?;
    }
    Ok(())
}

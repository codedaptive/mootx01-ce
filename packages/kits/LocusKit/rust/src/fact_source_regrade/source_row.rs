use super::*;

pub(super) fn source_row(source_id: &str, rows: &dyn RowStore) -> StorageResult<Option<StorageRow>> {
    let candidates = rows.query("drawers",
        Some(&crate::id_binding::text_id_eq(Column::new("drawers", "id"), source_id)),
        &[], None, None)?;
    Ok(crate::id_binding::preferred_row(&candidates, "id", source_id).cloned())
}

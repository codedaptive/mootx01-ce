use super::*;
use crate::error::walk_text_predicate_columns;
use std::cell::OnceCell;

pub(super) fn validate_dataset_text_predicate(
    conn: &Connection,
    table_name: &str,
    predicate: Option<&StoragePredicate>,
) -> StorageResult<()> {
    let declared = OnceCell::new();
    let checked = walk_text_predicate_columns(table_name, predicate, |column| {
        let columns = declared.get_or_init(|| dataset_declared_columns(conn, table_name)).as_ref().ok()?.as_ref()?;
        let native = columns.get(column)?;
        Some(if native == "TEXT" { Ok(()) } else { Err(native.clone()) })
    });
    match declared.into_inner() {
        Some(Err(error)) => Err(error),
        _ => checked,
    }
}

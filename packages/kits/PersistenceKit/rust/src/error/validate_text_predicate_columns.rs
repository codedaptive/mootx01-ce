use super::{walk_text_predicate_columns, StorageResult};
use crate::layout_signature::column_type_name;
use crate::predicate::StoragePredicate;
use crate::types::ColumnType;

pub(crate) fn validate_text_predicate_columns(
    table: &str,
    predicate: Option<&StoragePredicate>,
    column_type: impl Fn(&str) -> Option<ColumnType>,
) -> StorageResult<()> {
    walk_text_predicate_columns(table, predicate, |column| {
        column_type(column).map(|declared| {
            if declared.is_stored_as_text() {
                Ok(())
            } else {
                Err(column_type_name(declared).to_string())
            }
        })
    })
}

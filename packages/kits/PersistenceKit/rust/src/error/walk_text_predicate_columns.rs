use super::{validate_sql_identifier, StorageError, StorageResult};
use crate::predicate::StoragePredicate;
use crate::types::ColumnType;

pub(crate) fn walk_text_predicate_columns(
    table: &str,
    predicate: Option<&StoragePredicate>,
    stored_as_text: impl Fn(&str) -> Option<Result<(), String>>,
) -> StorageResult<()> {
    predicate.map_or(Ok(()), |predicate| check(table, predicate, &stored_as_text))
}

fn check(
    table: &str,
    predicate: &StoragePredicate,
    stored_as_text: &dyn Fn(&str) -> Option<Result<(), String>>,
) -> StorageResult<()> {
    match predicate {
        StoragePredicate::And(parts) | StoragePredicate::Or(parts) => {
            parts.iter().try_for_each(|part| check(table, part, stored_as_text))
        }
        StoragePredicate::Not(inner) | StoragePredicate::Literal(inner) => check(table, inner, stored_as_text),
        StoragePredicate::IsText(column) => {
            validate_sql_identifier(&column.name)?;
            match stored_as_text(&column.name) {
                None => Err(StorageError::UndeclaredColumn {
                    table: table.to_string(),
                    column: column.name.clone(),
                }),
                Some(Ok(())) => Ok(()),
                Some(Err(actual)) => Err(StorageError::TypeMismatch {
                    column: column.name.clone(),
                    expected: ColumnType::Text,
                    actual,
                }),
            }
        }
        _ => Ok(()),
    }
}

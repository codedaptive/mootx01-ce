use super::{validate_projected_columns, validate_sql_identifier, StorageError, StorageResult};
use crate::layout_signature::column_type_name;
use crate::schema::TableDeclaration;
use crate::types::ColumnType;
use crate::GroupKey;

pub(crate) fn validate_group_column(
    table: &str,
    group_by: &GroupKey,
    declaration: Option<&TableDeclaration>,
) -> StorageResult<()> {
    let column = group_by.column();
    validate_sql_identifier(table)?;
    validate_sql_identifier(column)?;
    let Some(declaration) = declaration else {
        return Err(StorageError::UndeclaredColumn {
            table: table.to_string(),
            column: column.to_string(),
        });
    };
    validate_projected_columns(
        table,
        &[column.to_string()],
        Some(&declaration.projectable_column_names()),
    )?;
    match declaration.declared_column_type(column) {
        Some(declared_type) if declared_type != ColumnType::Text => Err(StorageError::TypeMismatch {
            column: column.to_string(),
            expected: ColumnType::Text,
            actual: column_type_name(declared_type).to_string(),
        }),
        _ => Ok(()),
    }
}

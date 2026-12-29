//! A declared column's type.

use super::*;

pub(super) fn table_column_type(
    schema: Option<&SchemaDeclaration>,
    table: &str,
    column: &str,
) -> Option<ColumnType> {
    schema?.tables.iter().find(|t| t.name == table)?.declared_column_type(column)
}

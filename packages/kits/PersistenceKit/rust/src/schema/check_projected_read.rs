//! `check_projected_read`: the S-190 check a projected read runs before any SQL.

use super::{SchemaDeclaration, TableDeclaration};

/// The S-190 check for a projected read of `table` against `schema`: every
/// name in `columns` must be a safe identifier and a column the table's
/// declaration names (see [`TableDeclaration::projectable_column_names`]). A
/// schema that does not declare `table` passes the declaration half, so each
/// backend keeps its own undeclared-table behaviour. An empty `columns` is a
/// full read and is not checked. The SQLite and PostgreSQL row stores call this
/// before they add key metadata to a select list and before any SQL is built.
/// The InMemory row store calls `validate_projected_columns` directly with the
/// same declared set.
pub(crate) fn check_projected_read(
    schema: Option<&SchemaDeclaration>,
    table: &str,
    columns: &[&str],
) -> crate::error::StorageResult<()> {
    let projected: Vec<String> = columns.iter().map(|c| c.to_string()).collect();
    let declared = schema
        .and_then(|s| s.tables.iter().find(|t| t.name == table))
        .map(TableDeclaration::projectable_column_names);
    crate::error::validate_projected_columns(table, &projected, declared.as_ref())
}

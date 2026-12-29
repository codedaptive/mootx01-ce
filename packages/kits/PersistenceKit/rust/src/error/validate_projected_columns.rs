//! `validate_projected_columns`: the projected-read column check (S-190).

use super::{validate_sql_identifier, StorageError, StorageResult};

/// Check the column names of a projected read against the table's declaration
/// (S-190). The one check every backend and dataset route runs before it adds
/// its own key metadata to the select list. A row store runs it before any SQL
/// is issued; a dataset route runs the identifier checks (it is called with
/// `declared` of `None`) before schema discovery and the declaration check
/// before the row SELECT.
///
/// Checks run in this order, the same in both ports:
/// 1. An empty `columns` list is a full read (S-171): `Ok(())`, no check at all.
/// 2. `table` must pass [`validate_sql_identifier`]; a failure is
///    `InvalidIdentifier` carrying the table name.
/// 3. Every column, in caller order, must pass [`validate_sql_identifier`]; the
///    first failure is `InvalidIdentifier` carrying that name. Every identifier
///    check runs before any declaration check.
/// 4. `declared` of `None` means the table has no declaration: `Ok(())`, as
///    today, and each backend keeps its own undeclared-table behaviour.
/// 5. The first column, in caller order, that is not in `declared` is
///    `UndeclaredColumn { table, column }`.
///
/// `declared` holds the names of the table declaration's columns and its
/// generated columns. The declaration machinery adds no implicit columns, so a
/// name such as `row_id` or `hlc` counts as declared only where the declaration
/// names it. The store's own key metadata (`keyID`) is added after this check
/// and is never passed in, so it is never refused.
pub fn validate_projected_columns(
    table: &str,
    columns: &[String],
    declared: Option<&std::collections::HashSet<String>>,
) -> StorageResult<()> {
    if columns.is_empty() {
        return Ok(());
    }
    validate_sql_identifier(table)?;
    for column in columns {
        validate_sql_identifier(column)?;
    }
    let Some(declared) = declared else {
        return Ok(());
    };
    for column in columns {
        if !declared.contains(column) {
            return Err(StorageError::UndeclaredColumn {
                table: table.to_string(),
                column: column.clone(),
            });
        }
    }
    Ok(())
}

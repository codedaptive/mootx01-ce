//! Whether a table has a `row_id` column.

use super::*;

/// Resolve the no-declared-PK `row_id` fallback (SPEC B-11). Ordinary declared
/// columns exclude generated columns; otherwise probe the statement's connection
/// without caching the result, so DDL is visible to the next statement.
/// `pragma_table_info` omits generated columns. An absent column skips the key
/// pre-read; a probe error fails the mutation instead of hiding a read failure.
pub(super) fn sqlite_has_row_id_column(
    conn: &Connection,
    schema: Option<&SchemaDeclaration>,
    table: &str,
) -> StorageResult<bool> {
    if schema
        .and_then(|s| s.tables.iter().find(|t| t.name == table))
        .is_some_and(|declaration| declaration.columns.iter().any(|column| column.name == "row_id"))
    {
        return Ok(true);
    }
    conn.query_row(
        "SELECT 1 FROM pragma_table_info(?1) WHERE name = 'row_id'",
        [table],
        |_| Ok(()),
    )
    .optional()
    .map(|row| row.is_some())
    .map_err(|e| map_sql_err(e, table))
}

//! The names of a table's visible columns.

use crate::{MigrationResult, query_names};
use rusqlite::Connection;

/// The names of a table's visible columns, in column order: the ones an INSERT
/// can name. `pragma_table_xinfo` marks a generated column with `hidden` 2 or 3,
/// and an INSERT into a generated column is an error, so generated columns are
/// left out. The engine recomputes them from the rows the rewrite writes.
pub(crate) fn visible_columns(conn: &Connection, table: &str) -> MigrationResult<Vec<String>> {
    query_names(
        conn,
        "SELECT name FROM pragma_table_xinfo(?1, 'main') WHERE hidden = 0 ORDER BY cid;",
        [table],
    )
}

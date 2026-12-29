//! Runs a one-row count query for one table.

use crate::{MigrationResult, rowid_step_error};
use rusqlite::Connection;

/// Runs a one-row count query with the table name bound as its only parameter.
pub(crate) fn count_for_table(conn: &Connection, sql: &str, table: &str) -> MigrationResult<i64> {
    conn.query_row(sql, [table], |row| row.get::<_, i64>(0))
        .map_err(rowid_step_error)
}

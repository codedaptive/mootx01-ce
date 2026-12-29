//! One table's row count.

use crate::{MigrationResult, sql_identifier_quoted, sqlite_error};
use rusqlite::Connection;

/// One table's row count. A missing table or a wrong key surfaces as an error,
/// never as zero — a fabricated zero could make a truncated copy "match" an
/// empty table.
pub fn count_rows(conn: &Connection, table: &str) -> MigrationResult<i64> {
    let sql = format!("SELECT COUNT(*) FROM {};", sql_identifier_quoted(table));
    conn.query_row(&sql, [], |r| r.get(0))
        .map_err(|e| sqlite_error(format!("count {table}"), e.to_string()))
}

//! Whether a table has a column.

use super::*;

/// True when `table` has a column named `column`. PRAGMA table_info returns
/// one row per column with the name at index 1; a table that does not exist
/// returns no rows, and a failed probe reads as absent so the callers'
/// idempotent DDL takes the conservative branch.
pub(super) fn column_exists(conn: &rusqlite::Connection, table: &str, column: &str) -> bool {
    conn.prepare(&format!("PRAGMA table_info({})", quote_identifier(table)))
        .and_then(|mut stmt| {
            let mut rows = stmt.query([])?;
            while let Some(row) = rows.next()? {
                let name: String = row.get(1)?;
                if name == column {
                    return Ok(true);
                }
            }
            Ok(false)
        })
        .unwrap_or(false)
}

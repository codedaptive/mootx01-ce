use crate::error::StorageResult;
use rusqlite::{Connection, OptionalExtension};

pub fn main_base_table_exists(conn: &Connection, name: &str) -> StorageResult<bool> {
    conn.query_row(
        "SELECT 1 FROM main.sqlite_master \
         WHERE type = 'table' AND name = ?1 COLLATE NOCASE LIMIT 1",
        [name],
        |_| Ok(()),
    )
    .optional()
    .map(|row| row.is_some())
    .map_err(|e| super::map_sql_err(e, name))
}

use super::*;

pub(super) fn has_no_tables(conn: &Connection) -> StorageResult<bool> {
    conn
        .query_row(
            "SELECT NOT EXISTS (SELECT 1 FROM main.sqlite_master WHERE type = 'table')",
            [],
            |row| row.get(0),
        )
        .map_err(|e| map_sql_err(e, "main.sqlite_master"))
}

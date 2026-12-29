//! The inventory snapshot's row count of a table.

use super::*;

pub(super) fn sqlite_snapshot_row_count(
    table_conn: &Connection,
    table: &str,
    limits: InventorySnapshotLimits,
) -> InventorySnapshotResult<usize> {
    let scan_limit = i64::try_from(limits.max_rows_per_table().saturating_add(1)).map_err(|_| {
        InventorySnapshotError::from(StorageError::BackendError {
            underlying: "inventory snapshot row limit is outside SQLite range".to_owned(),
        })
    })?;
    let count: i64 = table_conn
        .query_row(
            &format!("SELECT COUNT(*) FROM (SELECT 1 FROM {} LIMIT ?1)", quote_identifier(table)),
            [scan_limit],
            |row| row.get(0),
        )
        .map_err(|error| InventorySnapshotError::from(map_sql_err(error, table)))?;
    usize::try_from(count).map_err(|_| {
        InventorySnapshotError::from(StorageError::BackendError {
            underlying: format!("inventory snapshot count for {table} is outside usize"),
        })
    })
}

use super::*;
use crate::storage::SqliteSynchronous;

pub(super) fn apply_connection_pragmas(conn: &Connection, synchronous: SqliteSynchronous) -> StorageResult<()> {
    apply_synchronous(conn, synchronous)?;
    conn.execute_batch(&format!(
        "PRAGMA journal_size_limit={JOURNAL_SIZE_LIMIT_BYTES}; PRAGMA foreign_keys=ON; PRAGMA mmap_size=2147483648;"
    ))
    .map_err(pragma_error)
}

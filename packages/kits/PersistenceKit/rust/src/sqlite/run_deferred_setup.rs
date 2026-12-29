use super::*;
use crate::storage::SqliteSynchronous;

pub(super) fn run_deferred_setup(conn: &Connection, synchronous: SqliteSynchronous) -> StorageResult<()> {
    let reported: String = conn
        .query_row("PRAGMA journal_mode=WAL", [], |r| r.get(0))
        .map_err(pragma_error)?;
    require_wal_journal_mode(&reported, conn.path().is_some_and(|p| !p.is_empty()))?;
    apply_connection_pragmas(conn, synchronous)
}

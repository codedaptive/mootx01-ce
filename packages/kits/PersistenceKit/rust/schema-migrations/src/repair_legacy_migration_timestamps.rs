use persistence_kit::{StorageError, StorageResult};
use rusqlite::Connection;
use crate::normalize_migration_timestamps::normalize_migration_timestamps;

pub(super) fn repair_legacy_migration_timestamps(conn: &Connection, timestamp: &str) -> StorageResult<()> {
    let backend = |e: rusqlite::Error| StorageError::BackendError { underlying: e.to_string() };
    let has_ledger: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = '_storagekit_migrations')",
        [], |row| row.get(0),
    ).map_err(backend)?;
    if !has_ledger {
        return Ok(());
    }
    let needs_normalization: bool = conn.query_row(
        r#"SELECT EXISTS(SELECT 1 FROM "_storagekit_migrations" NOT INDEXED
           WHERE typeof("applied_at") = 'integer'
              OR (typeof("applied_at") = 'text'
                  AND "applied_at" = '1970-01-01T00:00:00.000Z'))"#,
        [], |row| row.get(0),
    ).map_err(backend)?;
    if !needs_normalization {
        return Ok(());
    }
    normalize_migration_timestamps(conn, timestamp)
}

//! The connection-local cache and temporary-store PRAGMAs an
//! `EstateConfiguration` asks for (`sqlite_cache_size`, `sqlite_temp_store`).

use crate::error::{StorageError, StorageResult};
use crate::storage::{EstateConfiguration, SqliteTempStore};
use rusqlite::Connection;

/// Sets `PRAGMA cache_size` when `config.sqlite_cache_size` is set (verbatim:
/// positive is pages, negative is KiB), then `PRAGMA temp_store = MEMORY`
/// when `config.sqlite_temp_store` is `Memory`. An unset option issues no
/// PRAGMA, so the connection keeps SQLite's default. Both settings are
/// connection-local: every connection the configuration opens runs this after
/// its other setup PRAGMAs. A failed PRAGMA is `BackendError` ("sqlite pragmas: …").
pub(crate) fn apply_cache_and_temp_store(conn: &Connection, config: &EstateConfiguration) -> StorageResult<()> {
    let mut batch = String::new();
    if let Some(n) = config.sqlite_cache_size {
        batch.push_str(&format!("PRAGMA cache_size = {n};"));
    }
    if config.sqlite_temp_store == SqliteTempStore::Memory {
        batch.push_str("PRAGMA temp_store = MEMORY;");
    }
    if batch.is_empty() {
        return Ok(());
    }
    conn.execute_batch(&batch).map_err(|e| StorageError::BackendError {
        underlying: format!("sqlite pragmas: {e}"),
    })
}

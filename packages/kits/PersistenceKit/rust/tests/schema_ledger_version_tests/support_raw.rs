//! Raw SQLite access for the ledger cases: file bytes, the ledger row and planted versions.

use crate::common::ScratchDir;
use persistence_kit::error::StorageError;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::sqlite::SqliteStorage;
use persistence_kit::Storage;
use super::support::*;

/// A raw read-write connection to the SQLite file at `path`, beside the storage.
pub(super) fn raw_sqlite(path: &str) -> rusqlite::Connection {
    persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        .expect("raw open")
        .expect("raw connection")
}

/// The bytes of the database file and of its `-wal` sidecar, so a write
/// through either shows as a change.
/// The database file must exist and read: a failed read panics rather than
/// compare equal to another failed read and hide a change.
/// SQLite creates an empty `-wal` on the first read in WAL mode, so only a
/// missing `-wal` (`NotFound`) reads as empty bytes; any other io error
/// panics, and any non-empty `-wal` is still a write.
pub(super) fn sqlite_file_bytes(path: &str) -> (Vec<u8>, Vec<u8>) {
    let main = std::fs::read(path).expect("the SQLite database file exists and reads");
    let wal = match std::fs::read(format!("{path}-wal")) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Vec::new(),
        Err(error) => panic!("reading the -wal sidecar failed: {error}"),
    };
    (main, wal)
}

/// Whether `sqlite_master` names `_storagekit_migrations`, read through a
/// separate read-only connection so the check itself writes nothing.
pub(super) fn raw_sqlite_has_ledger(path: &str) -> bool {
    let conn = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("raw read-only open")
        .expect("raw read-only connection");
    let count: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE name = '_storagekit_migrations'",
            [],
            |r| r.get(0),
        )
        .expect("raw sqlite_master read");
    count != 0
}

/// The stored value and storage class of kit `k`'s ledger row, read raw.
pub(super) fn raw_ledger_row(path: &str) -> (String, String) {
    raw_sqlite(path)
        .query_row(
            r#"SELECT CAST("version" AS TEXT), typeof("version") FROM "_storagekit_migrations" WHERE "kit_id" = 'k'"#,
            [],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)),
        )
        .expect("raw ledger row")
}

/// A SQLite estate whose ledger exists (created by kit `setup`'s open) and
/// holds a row for kit `k` whose version is the SQL literal `version_sql`,
/// written raw. The ledger has every column, so only the stored value varies.
pub(super) fn sqlite_with_stored_version(tag: &str, version_sql: &str) -> (ScratchDir, String, SqliteStorage) {
    let dir = ScratchDir::new(tag);
    let path = dir.file("estate.sqlite");
    let storage = sqlite_at(&path);
    storage
        .open(&SchemaDeclaration::new(SETUP_KIT, 1, vec![]))
        .expect("kit setup's open creates the ledger");
    raw_sqlite(&path)
        .execute_batch(&format!(
            r#"INSERT INTO "_storagekit_migrations" ("kit_id", "version", "applied_at")
               VALUES ('k', {version_sql}, '2026-01-01T00:00:00Z')"#
        ))
        .expect("raw insert of kit k's ledger row");
    (dir, path, storage)
}

/// A SQLite estate whose ledger row for kit `k` holds the TEXT 'abc'.
pub(super) fn sqlite_with_text_version(tag: &str) -> (ScratchDir, String, SqliteStorage) {
    sqlite_with_stored_version(tag, "'abc'")
}

/// The `BackendError` both reads, and `open`, return for an INTEGER ledger
/// version outside `i32`, the width of `SchemaLedgerVersion::Version`.
pub(super) fn out_of_i32_range(value: i64) -> StorageError {
    StorageError::BackendError {
        underlying: format!(
            "_storagekit_migrations.version for kit k is outside the i32 range: {value}"
        ),
    }
}

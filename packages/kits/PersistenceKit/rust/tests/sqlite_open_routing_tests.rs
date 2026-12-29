// codechi:test rit
//! The PK `sqlite_open_v2` function through the kit's crate root (R-261, R-272).
//!
//! EstateEncryption owns the gate that reads the process's recorded
//! `sqlite3_initialize` result before opening anything. PK exposes it through
//! `persistence_kit::sqlite_open_v2`, mapping the outer error to `StorageError`
//! while leaving the inner rusqlite open result unchanged.
//!
//! On a healthy process the PK function returns `Ok(Ok(conn))` with a working
//! in-memory connection and `StorageError` as its outer error type. The typed rc21
//! refusal renders the pinned Display text without a backend prefix. With
//! `test-support`, the storage-open refusal twin drives `SqliteStorage::new` through
//! the forwarded initialization seam. `sqlite_init_seam_forward_tests/` covers
//! the gate itself.
//!
//! The read-only open refusal test has twins in both ports. Swift's connection
//! reopen and geometry reopen refusal tests have no Rust counterpart because
//! Rust has no reopen or geometry-swap path.

use persistence_kit::StorageError;

/// The Display text of `SqliteInitializeFailed { rc: 21 }`, pinned byte for byte.
const PINNED_REFUSAL_RC21: &str = concat!(
    "SQLite failed to initialise in this process (rc=21); every open routed through ",
    "sqliteOpenV2 is refused until the process restarts, and nothing was opened",
);

/// On a healthy process the PK function returns a working in-memory connection
/// with `StorageError` as its outer error type and the inner open result intact.
#[test]
fn sqlite_open_v2_opens_an_in_memory_database() {
    let opened: Result<rusqlite::Result<rusqlite::Connection>, StorageError> =
        persistence_kit::sqlite_open_v2(":memory:", rusqlite::OpenFlags::default());
    let conn = match opened {
        Ok(Ok(conn)) => conn,
        Ok(Err(e)) => panic!("an in-memory open must succeed on a healthy process: {e}"),
        Err(e) => panic!("the gate must not refuse on a healthy process: {e}"),
    };
    let one: i64 = conn
        .query_row("SELECT 1", [], |row| row.get(0))
        .expect("SELECT 1 must answer on the opened connection");
    assert_eq!(one, 1);
}

/// The public storage error renders the rc21 refusal without a backend prefix.
#[test]
fn sqlite_initialize_failed_rc21_display_is_pinned() {
    let refusal = StorageError::SqliteInitializeFailed { rc: 21 };
    assert_eq!(refusal.to_string(), PINNED_REFUSAL_RC21);
}

/// A failed initialisation refuses both storage opens without creating estate files,
/// and the seam caches the failure. Twins Swift `storageOpenIsRefusedAfterAFailedInitialisation`.
#[cfg(feature = "test-support")]
#[test]
fn storage_open_is_refused_after_a_failed_initialisation() {
    use persistence_kit::test_support::{with_sqlite_initialize_override, SqliteInitializeOverride};
    use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage};
    use std::path::Path;
    use std::sync::Arc;

    let dir = crate::common::ScratchDir::new("storage-open-refused");
    let path = dir.file("refused.sqlite");
    let seam = Arc::new(SqliteInitializeOverride::new(|| 21));
    assert_eq!(seam.initialiser_runs(), 0, "before attempt 1: the initialiser must not have run");

    for attempt in 1..=2 {
        let config = EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 },
        );
        let refusal = with_sqlite_initialize_override(Arc::clone(&seam), || SqliteStorage::new(config).err());
        assert!(refusal.is_some(), "attempt {attempt}: the storage opened despite a failed initialisation");
        assert_eq!(
            refusal,
            Some(StorageError::SqliteInitializeFailed { rc: 21 }),
            "attempt {attempt}: the open must return the typed rc21 refusal"
        );
        let err = refusal.unwrap();
        assert_eq!(err.to_string(), PINNED_REFUSAL_RC21, "attempt {attempt}: refusal text differs");
        assert!(!Path::new(&path).exists(), "attempt {attempt}: the refused open created the estate");
        for suffix in ["-wal", "-shm", "-journal"] {
            assert!(
                !Path::new(&format!("{path}{suffix}")).exists(),
                "attempt {attempt}: the refused open created the {suffix} sidecar"
            );
        }
        // This checks only that the key file was not written.
        assert!(!dir.path().join("db.key").exists(), "attempt {attempt}: the refused open wrote an install key");
    }
    assert_eq!(seam.initialiser_runs(), 1, "after attempt 2: the seam must cache its initialisation result");
}

/// A failed initialisation refuses read-only opens without changing the database.
/// Twins Swift `readOnlyOpenIsRefusedAfterAFailedInitialisation`.
#[cfg(feature = "test-support")]
#[test]
fn read_only_open_is_refused_after_a_failed_initialisation() {
    use persistence_kit::test_support::{with_sqlite_initialize_override, SqliteInitializeOverride};
    use std::sync::Arc;

    let dir = crate::common::ScratchDir::new("readonly-open-refused");
    let path = dir.file("readonly.sqlite");
    let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("the fixture open must not be refused")
        .expect("the fixture database must open");
    conn.execute_batch("CREATE TABLE t (x INTEGER)").expect("create the fixture table");
    drop(conn);
    let before = std::fs::read(&path).expect("read the fixture database");
    let seam = Arc::new(SqliteInitializeOverride::new(|| 21));
    assert_eq!(seam.initialiser_runs(), 0, "before attempt 1: the initialiser must not have run");

    for attempt in 1..=2 {
        let opened = with_sqlite_initialize_override(Arc::clone(&seam), || {
            persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        });
        match opened {
            Err(error) => assert_eq!(
                error,
                StorageError::SqliteInitializeFailed { rc: 21 },
                "attempt {attempt}: the open must return the typed rc21 refusal"
            ),
            Ok(_) => panic!("attempt {attempt}: the refused open must not return a connection or an inner open result"),
        }
        assert_eq!(
            std::fs::read(&path).expect("read the refused database"),
            before,
            "attempt {attempt}: the refused open changed the database"
        );
        assert_eq!(seam.initialiser_runs(), 1, "attempt {attempt}: the seam must cache its initialisation result");
    }

    let conn = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
        .expect("outside the seam the read-only open must not be refused")
        .expect("the read-only database must open");
    let one: i64 = conn.query_row("SELECT 1", [], |row| row.get(0)).expect("SELECT 1 must answer");
    assert_eq!(one, 1);
}

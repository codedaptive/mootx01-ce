// codechi:test zit
//! Unit tests: the DB file refuses a symlink and is created owner-only.

use super::*;
use crate::{BackendConfiguration, EstateConfiguration};
use std::os::unix::fs::symlink;
use uuid::Uuid;

/// Build a temporary directory path (not yet created) for a test DB.
/// A scratch directory (removed when it drops, pass or fail) and the
/// estate path inside it.
fn temp_db_path(tag: &str) -> (crate::test_scratch::ScratchDir, String) {
    let dir = crate::test_scratch::ScratchDir::new(&format!("persistence_kit_sectest_{tag}"));
    let db_path = dir.file("estate.sqlite");
    (dir, db_path)
}

// ── Symlink refusal ───────────────────────────────────────────────────

/// A symlink pre-planted at the database path must be refused with a
/// BackendError before `sqlite_open_v2` is called. Allowing a symlink
/// would let an attacker redirect all SQLite writes to an arbitrary file.
#[test]
fn refuses_symlink_at_db_path() {
    let (dir, db_path) = temp_db_path("symlink");
    // Plant a symlink at the DB path pointing at an innocuous target.
    let target = dir.path().join("decoy_target.txt");
    std::fs::write(&target, b"decoy").expect("write decoy");
    symlink(&target, &db_path).expect("plant symlink");

    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: db_path.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    match SqliteStorage::new(config) {
        Ok(_) => panic!("SqliteStorage::new should fail on a symlink at the DB path"),
        Err(StorageError::BackendError { ref underlying }) if underlying.contains("symbolic link") => {
            // Correct — rejected with a clear security message.
        }
        Err(e) => panic!("expected BackendError about symbolic link, got: {}", e),
    }
}

// ── 0600 mode on new DB file ──────────────────────────────────────────

/// A new estate database file must be created with owner-only permissions
/// (0600) so that other OS users cannot read or write the estate.
#[test]
fn new_db_file_has_0600_permissions() {
    let (_dir, db_path) = temp_db_path("perms");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: db_path.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    SqliteStorage::new(config).expect("new sqlite storage must succeed");
    // Verify the database file was created.
    let p = std::path::Path::new(&db_path);
    assert!(p.is_file(), "DB file must exist after SqliteStorage::new");
    // Verify permissions are 0600 (owner r/w only).
    use std::os::unix::fs::MetadataExt as _;
    let meta = std::fs::metadata(&db_path).expect("stat db file");
    let mode = meta.mode() & 0o777;
    assert_eq!(
        mode, 0o600,
        "new DB file must have 0600 permissions, got: {:o}",
        mode
    );
}

// ── Normal open of an existing regular file still works ───────────────

/// Opening an already-existing, regular (non-symlink) database file must
/// succeed. The guard does not block the normal open-existing-DB path.
#[test]
fn opens_existing_regular_db_file() {
    let (_dir, db_path) = temp_db_path("existing");
    // First open creates the file.
    let config1 = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: db_path.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    SqliteStorage::new(config1).expect("first open must succeed");
    // Second open of the same file must also succeed.
    let config2 = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: db_path.clone(),
            busy_timeout_secs: 5.0,
        },
    );
    SqliteStorage::new(config2).expect("reopen of existing regular file must succeed");
}

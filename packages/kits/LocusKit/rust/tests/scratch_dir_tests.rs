// codechi:test zit
//! The scratch-directory guard removes its directory, and the SQLite files
//! inside it, on a normal drop and on a panic that unwinds through the guard.
//! The storage is declared after the guard, so it closes first, as in the
//! migrated tests.

use crate::scratch::ScratchDir;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::tunnel::Tunnel;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::path::{Path, PathBuf};

const NOW: i64 = 1_700_000_000_000;

/// Opens a SQLite store at `path` and files one tunnel, so the WAL-mode
/// `-wal` and `-shm` siblings exist beside the database while it is open.
fn open_store_with_a_write(path: &str) -> SqliteDrawerStore {
    let store = SqliteDrawerStore::from_path(path, NOW, None, 5.0).expect("store");
    let mut t = Tunnel::new(
        "T1".to_string(),
        "w".to_string(),
        "r".to_string(),
        "w".to_string(),
        "r".to_string(),
        "relates".to_string(),
        "test".to_string(),
        NOW,
    );
    t.source_drawer_id = Some("s-T1".to_string());
    t.target_drawer_id = Some("t-T1".to_string());
    store.add_tunnel(&t).expect("add tunnel");
    store
}

/// The database file and both WAL-mode siblings, present while the store is open.
fn assert_sqlite_files_present(dir: &Path) {
    for name in ["estate.sqlite", "estate.sqlite-wal", "estate.sqlite-shm"] {
        assert!(dir.join(name).exists(), "{name} missing from {}", dir.display());
    }
}

#[test]
fn normal_drop_removes_the_directory_and_the_sqlite_files_in_it() {
    let dir = {
        let scratch = ScratchDir::new("normal-drop");
        let db_path = scratch.file("estate.sqlite");
        std::fs::write(scratch.path().join("note.txt"), b"scratch").expect("write note");
        let _store = open_store_with_a_write(&db_path);
        assert_sqlite_files_present(scratch.path());
        scratch.path().to_path_buf()
    };
    assert!(!dir.exists(), "dropping the guard must remove {}", dir.display());
}

#[test]
fn a_panic_that_unwinds_through_the_guard_still_removes_the_directory() {
    let mut seen: Option<PathBuf> = None;
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        let scratch = ScratchDir::new("unwind");
        seen = Some(scratch.path().to_path_buf());
        std::fs::write(scratch.path().join("note.txt"), b"scratch").expect("write note");
        let db_path = scratch.file("estate.sqlite");
        let _store = open_store_with_a_write(&db_path);
        assert_sqlite_files_present(scratch.path());
        panic!("simulated failing assertion");
    }));
    assert!(outcome.is_err(), "the closure must have panicked");
    let dir = seen.expect("the closure reached the guard");
    assert!(!dir.exists(), "unwinding must remove {}", dir.display());
}

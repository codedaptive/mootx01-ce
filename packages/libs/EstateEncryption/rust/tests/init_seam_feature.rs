// codechi:test zut
//! External-crate proof of S-84's opt-in, thread-local initialization refusal seam.

use estate_encryption::{
    open_raw, sqlite_open_v2, with_sqlite_initialize_override, MigrationError,
    SqliteInitializeOverride,
};
use std::path::PathBuf;
use std::sync::{atomic::{AtomicUsize, Ordering}, Arc};

static COUNTER: AtomicUsize = AtomicUsize::new(0);

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "estate-init-seam-{}-{}",
            std::process::id(),
            COUNTER.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir(&path).expect("create unique scratch directory");
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        std::fs::remove_dir_all(&self.0).expect("remove scratch directory");
    }
}

fn assert_open_succeeds() {
    sqlite_open_v2(":memory:", rusqlite::OpenFlags::default())
        .expect("initialization succeeds")
        .expect("connection opens");
}

#[test]
fn refusal_precedes_both_open_paths_and_initialises_once() {
    let dir = Scratch::new();
    let path = dir.0.join("refused.sqlite");
    let seam = Arc::new(SqliteInitializeOverride::new(|| rusqlite::ffi::SQLITE_ERROR));
    assert_eq!(seam.initialiser_runs(), 0);
    with_sqlite_initialize_override(Arc::clone(&seam), || {
        assert_eq!(
            sqlite_open_v2(&path, rusqlite::OpenFlags::default()).err(),
            Some(MigrationError::SqliteInitializeFailed { rc: rusqlite::ffi::SQLITE_ERROR })
        );
        assert!(!path.exists(), "sqlite_open_v2 must refuse before creating a file");
        assert_eq!(
            open_raw(&path, None).err(),
            Some(MigrationError::SqliteInitializeFailed { rc: rusqlite::ffi::SQLITE_ERROR })
        );
        assert!(!path.exists(), "open_raw must refuse before creating a file");
    });
    assert_eq!(seam.initialiser_runs(), 1, "both opens share one cached result");
    assert_eq!(seam.result(), rusqlite::ffi::SQLITE_ERROR);
    assert_eq!(seam.initialiser_runs(), 1);
    sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("scope exit restores the live initialization result")
        .expect("the same path now opens");
    assert!(path.exists());
}

#[test]
fn nested_scope_restores_outer_override_then_live_result() {
    let outer = Arc::new(SqliteInitializeOverride::new(|| rusqlite::ffi::SQLITE_OK));
    let inner = Arc::new(SqliteInitializeOverride::new(|| rusqlite::ffi::SQLITE_ERROR));
    with_sqlite_initialize_override(Arc::clone(&outer), || {
        with_sqlite_initialize_override(Arc::clone(&inner), || {
            assert_eq!(
                sqlite_open_v2(":memory:", rusqlite::OpenFlags::default()).err(),
                Some(MigrationError::SqliteInitializeFailed { rc: rusqlite::ffi::SQLITE_ERROR })
            );
        });
        assert_open_succeeds();
        assert_eq!(outer.initialiser_runs(), 1, "the outer seam was restored and consulted");
    });
    assert_eq!(inner.initialiser_runs(), 1);
    assert_open_succeeds();
}

#[test]
fn unwind_restores_live_result() {
    let seam = Arc::new(SqliteInitializeOverride::new(|| rusqlite::ffi::SQLITE_ERROR));
    let panic = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        with_sqlite_initialize_override(seam, || {
            assert_eq!(
                sqlite_open_v2(":memory:", rusqlite::OpenFlags::default()).err(),
                Some(MigrationError::SqliteInitializeFailed { rc: rusqlite::ffi::SQLITE_ERROR })
            );
            panic!("exercise override unwind guard");
        });
    }));
    let payload = panic.expect_err("the body must unwind");
    assert_eq!(payload.downcast_ref::<&str>(), Some(&"exercise override unwind guard"));
    assert_open_succeeds();
}

#[test]
fn spawned_thread_does_not_inherit_override() {
    let seam = Arc::new(SqliteInitializeOverride::new(|| rusqlite::ffi::SQLITE_ERROR));
    with_sqlite_initialize_override(seam, || {
        assert_eq!(
            sqlite_open_v2(":memory:", rusqlite::OpenFlags::default()).err(),
            Some(MigrationError::SqliteInitializeFailed { rc: rusqlite::ffi::SQLITE_ERROR })
        );
        std::thread::spawn(assert_open_succeeds).join().expect("spawned open succeeds");
    });
    assert_open_succeeds();
}

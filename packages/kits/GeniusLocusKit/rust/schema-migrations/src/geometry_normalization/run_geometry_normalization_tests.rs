// codechi:test rit
// The two tests that must act while the sibling exists live here, not in
// tests/geometry_normalization.rs, because the hook they drive is compiled
// only under #[cfg(test)], which an integration-test binary does not see.
// Over 150 lines: the tests of the geometry normalization run that need the sibling file in place; the conversion splits a test file only past 300 lines.

use super::read_reserve_bytes::read_reserve_bytes;
use super::test_hook::{TestHookStage, DESTINATION_OPEN_SEAM, TEST_HOOK};
use super::*;
use crate::test_scratch::ScratchDir;
use persistence_kit::encryption::sqlite_open_v2;
use persistence_kit::StorageError;
use rusqlite::OpenFlags;
use std::ffi::c_void;
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn sqlite_initialization_refusal_preserves_error_and_display() {
    let original = persistence_kit::StorageError::SqliteInitializeFailed { rc: 1 };
    let err = GeometryNormalizationError::from(original.clone());

    assert!(matches!(
        err,
        GeometryNormalizationError::SqliteInitialize(ref inner) if *inner == original
    ));
    assert_eq!(err.to_string(), original.to_string());
}

/// Clears the thread's hook on drop, so a panicking test leaves no hook
/// behind for the next test the harness runs on the same thread.
struct HookGuard;

impl HookGuard {
    fn set(hook: impl FnMut(TestHookStage, &Path) + 'static) -> Self {
        TEST_HOOK.with(|h| *h.borrow_mut() = Some(Box::new(hook)));
        HookGuard
    }
}

impl Drop for HookGuard {
    fn drop(&mut self) {
        TEST_HOOK.with(|h| *h.borrow_mut() = None);
    }
}

struct DestinationOpenSeamGuard;

impl DestinationOpenSeamGuard {
    fn set(seam: std::sync::Arc<persistence_kit::test_support::SqliteInitializeOverride>) -> Self {
        DESTINATION_OPEN_SEAM.with(|cell| *cell.borrow_mut() = Some(seam));
        Self
    }
}

impl Drop for DestinationOpenSeamGuard {
    fn drop(&mut self) {
        DESTINATION_OPEN_SEAM.with(|cell| *cell.borrow_mut() = None);
    }
}

#[test]
fn destination_open_initialize_refusal_removes_the_sibling() {
    use persistence_kit::test_support::SqliteInitializeOverride;
    use std::sync::Arc;

    let (_dir, path, sibling) = scratch_estate("destination-init-refusal");
    make_raw_reserve_estate(&path, 2);
    assert_eq!(read_reserve_bytes(&path), 12);
    let before = fs::read(&path).expect("read estate");
    let seam = Arc::new(SqliteInitializeOverride::new(|| rusqlite::ffi::SQLITE_NOMEM));
    let _guard = DestinationOpenSeamGuard::set(seam.clone());

    let error = run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).expect_err("destination open must refuse");
    assert!(matches!(error, GeometryNormalizationError::SqliteInitialize(
        StorageError::SqliteInitializeFailed { rc: rusqlite::ffi::SQLITE_NOMEM }
    )), "unexpected error: {error:?}");
    assert_eq!(error.to_string(), StorageError::SqliteInitializeFailed { rc: rusqlite::ffi::SQLITE_NOMEM }.to_string());
    assert!(!sibling.exists(), "destination refusal must remove the sibling");
    assert_eq!(fs::read(&path).expect("read estate after refusal"), before);
    assert_eq!(seam.initialiser_runs(), 1);
}

/// A plaintext estate with per-page reserve 12 and `row_count` rows: the
/// same fixture tests/geometry_normalization/support.rs builds. Opcode 38 is
/// SQLITE_FCNTL_RESERVE_BYTES; it must precede the first page write.
fn make_raw_reserve_estate(path: &Path, row_count: usize) {
    let conn = sqlite_open_v2(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
    )
    .expect("SQLite initialisation refused")
    .expect("open fixture");
    let mut reserve_bytes: i32 = 12;
    let rc = unsafe {
        rusqlite::ffi::sqlite3_file_control(
            conn.handle(),
            std::ptr::null(),
            38,
            &mut reserve_bytes as *mut i32 as *mut c_void,
        )
    };
    assert_eq!(rc, rusqlite::ffi::SQLITE_OK, "SQLITE_FCNTL_RESERVE_BYTES rc={rc}");
    conn.execute_batch(
        "PRAGMA journal_mode = WAL; \
         CREATE TABLE fixture_rows (id INTEGER PRIMARY KEY, value TEXT NOT NULL);",
    )
    .expect("fixture schema");
    for i in 0..row_count {
        conn.execute("INSERT INTO fixture_rows (value) VALUES (?1)", [format!("row{i}")])
            .expect("fixture row");
    }
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").expect("fixture checkpoint");
}

/// The estate path and its sibling path inside a fresh scratch directory.
fn scratch_estate(tag: &str) -> (ScratchDir, PathBuf, PathBuf) {
    let dir = ScratchDir::new(&format!("geo-{tag}"));
    let path = dir.join("estate.sqlite3");
    let sibling = dir.join("estate.geo_normalize_tmp.sqlite3");
    (dir, path, sibling)
}

/// While normalization runs, the sibling is mode 0600. The hook reads the
/// mode at the moment the sibling exists, before SQLite opens it.
#[cfg(unix)]
#[test]
fn sibling_mode_is_owner_only_while_normalizing() {
    use std::os::unix::fs::MetadataExt;
    use std::rc::Rc;
    let (_dir, path, sibling) = scratch_estate("sibmode");
    make_raw_reserve_estate(&path, 5);

    let observed: Rc<std::cell::Cell<Option<u32>>> = Rc::default();
    let observed_hook = observed.clone();
    let _hook = HookGuard::set(move |stage, sib| {
        if stage == TestHookStage::SiblingCreated {
            observed_hook.set(Some(fs::metadata(sib).expect("sibling exists").mode()));
        }
    });

    let report = run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission())).expect("run_geometry_normalization");
    assert!(report.normalized, "a reserve=12 estate must normalize");

    let mode = observed.get().expect("the SiblingCreated hook must fire on a normalizing run");
    assert_eq!(mode & 0o777, 0o600, "sibling must have mode 0o600 while normalization is running");
    assert!(!sibling.exists(), "the sibling is renamed onto the canonical path");
}

/// A run that fails after the sibling exists leaves no sibling behind.
/// The hook makes the canonical path a directory just before the rename,
/// so fs::rename fails with EISDIR and the rename error path must remove
/// the sibling.
#[cfg(unix)]
#[test]
fn failed_run_leaves_no_sibling() {
    let (_dir, path, sibling) = scratch_estate("fail");
    make_raw_reserve_estate(&path, 5);

    let canonical = path.clone();
    let _hook = HookGuard::set(move |stage, sib| {
        if stage == TestHookStage::BeforeRename {
            assert!(sib.exists(), "the sibling exists before the rename");
            fs::remove_file(&canonical).expect("remove canonical");
            fs::create_dir(&canonical).expect("canonical becomes a directory");
        }
    });

    let result = run_geometry_normalization(&path, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()));

    assert!(
        matches!(result, Err(GeometryNormalizationError::Io(_))),
        "renaming onto a directory must fail with an I/O error, got {result:?}"
    );
    assert!(!sibling.exists(), "the rename error path must remove the sibling");
}

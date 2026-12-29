// codechi:test rit
// ---------------------------------------------------------------------------
// 1. The check: characterization of `require_current`
// Past 150 lines: the check's nine tests and the four helpers only they use.
// ---------------------------------------------------------------------------

use std::ffi::c_void;
use std::path::Path;
use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatStore, EstateFormatVersion, MigrationRequiredCause};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use rusqlite::OpenFlags;

use super::support::{sqlite_backing, stamp_format, stamped_backing, Expect, Stamp, DB, NOW};
use crate::estate_format_write_log::{disk_state, CountingStorage, DiskState};
use crate::scratch::ScratchDir;

/// Run `require_current` on a stamp state through a counting storage. The
/// disk is read before and after the call, on the open connection.
fn check_without_writes(
    stamp: Stamp,
) -> (Result<(), EstateFormatError>, Vec<String>, DiskState, DiskState) {
    let (scratch, backing) = stamped_backing(stamp);
    let before = disk_state(scratch.path(), DB);
    let (counted, log) = CountingStorage::wrap(Arc::clone(&backing));
    let result = EstateFormatStore::new(counted).require_current();
    let after = disk_state(scratch.path(), DB);
    (result, log.attempts(), before, after)
}

/// A plaintext estate whose pages reserve 12 bytes each: the foreign geometry
/// the migration capsule normalizes. The reserve is set with
/// SQLITE_FCNTL_RESERVE_BYTES before the first page write, as the geometry
/// normalization tests do, and checkpointed so the header is in the main file.
fn write_foreign_reserve_estate(path: &Path) {
    let conn = persistence_kit::encryption::sqlite_open_v2(
        path,
        OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
    )
    .expect("SQLite initialisation refused")
    .expect("open the raw estate");
    let mut reserve: i32 = 12;
    let rc = unsafe {
        rusqlite::ffi::sqlite3_file_control(
            conn.handle(),
            std::ptr::null(),
            38, // SQLITE_FCNTL_RESERVE_BYTES
            &mut reserve as *mut i32 as *mut c_void,
        )
    };
    assert_eq!(rc, rusqlite::ffi::SQLITE_OK, "SQLITE_FCNTL_RESERVE_BYTES");
    conn.execute_batch(
        "PRAGMA journal_mode = WAL; \
         CREATE TABLE _storagekit_migrations (kit_id TEXT NOT NULL PRIMARY KEY, version INTEGER NOT NULL, applied_at TEXT NOT NULL); \
         CREATE TABLE fixture_rows (id INTEGER PRIMARY KEY, value TEXT NOT NULL); \
         INSERT INTO fixture_rows (value) VALUES ('row0');",
    )
    .expect("raw foreign-geometry fixture");
    conn.execute(
        "INSERT INTO _storagekit_migrations VALUES (?1, ?2, '2024-01-01T00:00:00.000Z')",
        (persistence_kit::STORAGE_LAYOUT_KIT_ID, persistence_kit::STORAGE_LAYOUT_VERSION),
    ).unwrap();
    conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);").unwrap();
}

/// Byte 20 of the database header: the reserved bytes per page (SQLite file
/// format 3, section 1.3.8).
fn reserve_byte(path: &Path) -> u8 {
    std::fs::read(path).expect("read the estate file")[20]
}

#[test]
fn check_admits_current_1_19_without_writes() {
    let (result, attempts, before, after) = check_without_writes(Stamp::Current);
    assert_eq!(result, Ok(()));
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_refuses_1_17_exactly_and_writes_nothing() {
    let (result, attempts, before, after) = check_without_writes(Stamp::Historical1_17);
    assert_eq!(result, Err(refused(Stamp::Historical1_17)));
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_refuses_1_10_exactly_and_writes_nothing() {
    let (result, attempts, before, after) = check_without_writes(Stamp::Historical1_10);
    assert_eq!(result, Err(refused(Stamp::Historical1_10)));
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_refuses_future_9_9_exactly_and_writes_nothing() {
    let (result, attempts, before, after) = check_without_writes(Stamp::Future9_9);
    assert_eq!(result, Err(refused(Stamp::Future9_9)));
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_on_a_substrate_initialized_without_a_stamp_is_migration_required() {
    let scratch = ScratchDir::new("format-check-initialized");
    let backing = sqlite_backing(scratch.path());
    let _store = InMemoryDrawerStore::with_dyn_storage(Arc::clone(&backing), NOW, None)
        .expect("initialize the LocusKit layout");
    let before = disk_state(scratch.path(), DB);
    let (counted, log) = CountingStorage::wrap(Arc::clone(&backing));
    let result = EstateFormatStore::new(counted).require_current();
    let after = disk_state(scratch.path(), DB);
    assert_eq!(
        result,
        Err(EstateFormatError::MigrationRequired {
            current: EstateFormatVersion::CURRENT,
            cause: MigrationRequiredCause::Unstamped,
        })
    );
    assert!(log.attempts().is_empty(), "the check wrote: {:?}", log.attempts());
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_on_a_moved_ledger_entry_with_no_singleton_is_migration_required() {
    let (result, attempts, before, after) = check_without_writes(Stamp::Unstamped);
    assert_eq!(result, Err(refused(Stamp::Unstamped)));
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_reports_a_registered_missing_singleton_as_storage_and_writes_nothing() {
    let (result, attempts, before, after) = check_without_writes(Stamp::MissingSingleton);
    assert!(
        matches!(result, Err(EstateFormatError::Storage(_))),
        "a registered missing singleton is a Storage failure, got {result:?}"
    );
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

#[test]
fn check_reports_a_malformed_singleton_as_storage_and_writes_nothing() {
    let (result, attempts, before, after) = check_without_writes(Stamp::Malformed);
    assert!(
        matches!(result, Err(EstateFormatError::Storage(_))),
        "a malformed singleton is a Storage failure, got {result:?}"
    );
    assert!(attempts.is_empty(), "the check wrote: {attempts:?}");
    assert_eq!(before, after, "the check moved or changed estate files");
}

/// A current estate with foreign geometry (a reserve the capsule would zero)
/// is admitted and left alone. The check must not normalize it.
#[test]
fn check_leaves_current_foreign_geometry_unnormalized() {
    let scratch = ScratchDir::new("format-check-geometry");
    let path = scratch.path().join(DB);
    write_foreign_reserve_estate(&path);
    let backing = sqlite_backing(scratch.path());
    stamp_format(&backing, EstateFormatVersion::CURRENT);
    assert_eq!(reserve_byte(&path), 12, "precondition: the foreign reserve is on disk");
    let before = disk_state(scratch.path(), DB);
    let (counted, log) = CountingStorage::wrap(Arc::clone(&backing));
    let result = EstateFormatStore::new(counted).require_current();
    let after = disk_state(scratch.path(), DB);
    assert_eq!(result, Ok(()));
    assert!(log.attempts().is_empty(), "the check wrote: {:?}", log.attempts());
    assert_eq!(before, after, "the check moved or changed estate files");
    assert_eq!(reserve_byte(&path), 12, "the check must not normalize the reserve");
}

/// The exact error a refused stamp must produce.
fn refused(stamp: Stamp) -> EstateFormatError {
    match stamp.expected() {
        Expect::Refused(error) => error,
        _ => panic!("{stamp:?} is not an exact refusal"),
    }
}

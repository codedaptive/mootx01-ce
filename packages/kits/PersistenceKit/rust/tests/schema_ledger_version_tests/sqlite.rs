// codechi:test zit
//! The ledger-version reads on SQLite.

use crate::common::ScratchDir;
use persistence_kit::error::StorageError;
use persistence_kit::{SchemaLedgerVersion, Storage};
use super::support::*;
use super::support_raw::*;
use super::support_assertions::*;

// ─────────────────────────────────────────────────────────────────
// SQLite
// ─────────────────────────────────────────────────────────────────

/// G1: a new SQLite file, storage constructed, never opened, reads `Absent`
/// and 0, the reads leave the database file's bytes unchanged and write no WAL
/// content, and a raw read-only look finds no ledger table.
#[test]
fn sqlite_never_opened_reads_absent_and_writes_nothing() {
    let dir = ScratchDir::new("slv_sqlite_g1");
    let path = dir.file("estate.sqlite");
    let storage = sqlite_at(&path);
    let before = sqlite_file_bytes(&path);
    assert_never_opened_reads_absent(&storage);
    let after = sqlite_file_bytes(&path);
    assert_eq!(after.0, before.0, "the reads leave the database file unchanged");
    assert_eq!(after.1, before.1, "the reads write no WAL content");
    assert!(!raw_sqlite_has_ledger(&path), "the reads create no _storagekit_migrations table");
}

/// G4 on SQLite.
#[test]
fn sqlite_open_records_version_and_other_kit_reads_version_zero() {
    let storage = sqlite_scratch("slv_sqlite_g4");
    assert_open_records_version_and_other_kit_reads_zero(&*storage);
}

/// G5 on SQLite.
#[test]
fn sqlite_open_at_version_zero_reads_version_zero() {
    let storage = sqlite_scratch("slv_sqlite_g5");
    assert_open_at_version_zero_reads_version_zero(&*storage);
}

/// G6 on SQLite.
#[test]
fn sqlite_migrate_without_open_records_version() {
    let storage = sqlite_scratch("slv_sqlite_g6");
    assert_migrate_without_open_records_version(&*storage);
}

/// G7 on SQLite.
#[test]
fn sqlite_refused_open_leaves_ledger_absent() {
    let storage = sqlite_scratch("slv_sqlite_g7");
    assert_refused_open_leaves_ledger_absent(&*storage);
}

/// G8: a ledger table without a `version` column is a broken ledger, not an
/// absent one, and not version 0. Both reads are `BackendError`.
#[test]
fn sqlite_ledger_without_version_column_is_an_error_on_both_reads() {
    let dir = ScratchDir::new("slv_sqlite_g8");
    let path = dir.file("estate.sqlite");
    let storage = sqlite_at(&path);
    raw_sqlite(&path)
        .execute_batch(
            r#"CREATE TABLE "_storagekit_migrations" ("kit_id" TEXT PRIMARY KEY);
               INSERT INTO "_storagekit_migrations" ("kit_id") VALUES ('k')"#,
        )
        .expect("raw ledger without a version column");
    let current = storage.current_schema_version_for(KIT);
    assert!(
        matches!(current, Err(StorageError::BackendError { .. })),
        "a ledger without a version column must be BackendError, not 0: {current:?}"
    );
    let ledger = storage.schema_ledger_version_for(KIT);
    assert!(
        matches!(ledger, Err(StorageError::BackendError { .. })),
        "a ledger without a version column must be BackendError: {ledger:?}"
    );
}

/// G9: a ledger row whose version is the TEXT 'abc' is an error with the
/// rule-3 text on both reads, never 0.
#[test]
fn sqlite_text_version_is_an_error_on_both_reads() {
    let (_dir, _path, storage) = sqlite_with_text_version("slv_sqlite_g9");
    let expected = StorageError::BackendError { underlying: NOT_AN_INTEGER_TEXT.to_string() };
    assert_eq!(storage.current_schema_version_for(KIT), Err(expected.clone()), "never coerced to 0");
    assert_eq!(storage.schema_ledger_version_for(KIT), Err(expected));
}

/// G10 on SQLite: a failed catalog probe is an error on both reads. SQLite's
/// `close()` leaves the connection usable, so the failure comes from the seam
/// `fail_next_catalog_read_for_test`; the probe consumes it, so it is armed
/// before each read.
#[cfg(feature = "test-support")]
#[test]
fn sqlite_failed_catalog_probe_is_an_error_on_both_reads() {
    let storage = sqlite_scratch("slv_sqlite_g10");
    storage.open(&schema_with_t(1)).expect("kit k opens at version 1");
    storage.fail_next_catalog_read_for_test();
    let current = storage.current_schema_version_for(KIT);
    assert!(
        matches!(current, Err(StorageError::BackendError { .. })),
        "a failed probe must be BackendError, not a version: {current:?}"
    );
    storage.fail_next_catalog_read_for_test();
    let ledger = storage.schema_ledger_version_for(KIT);
    assert!(
        matches!(ledger, Err(StorageError::BackendError { .. })),
        "a failed probe must be BackendError: {ledger:?}"
    );
}

/// G11: an open over a ledger row whose version is the TEXT 'abc' is refused,
/// and the row keeps its stored value: the ladder does not replay over it.
#[test]
fn sqlite_open_over_text_version_is_refused_and_leaves_the_row() {
    let (_dir, path, storage) = sqlite_with_text_version("slv_sqlite_g11");
    let opened = storage.open(&schema_with_t(1));
    assert!(opened.is_err(), "an open over a non-integer ledger version must fail: {opened:?}");
    assert_eq!(
        raw_ledger_row(&path),
        ("abc".to_string(), "text".to_string()),
        "the refused open leaves the ledger row unchanged"
    );
}

/// The i32 boundaries of a stored ledger version: `i32::MIN` and `i32::MAX`,
/// stored as INTEGER, are read back exactly by both reads.
#[test]
fn sqlite_ledger_version_at_the_i32_bounds_is_read_exactly() {
    for (tag, bound) in [("slv_sqlite_i32_min", i32::MIN), ("slv_sqlite_i32_max", i32::MAX)] {
        let (_dir, _path, storage) = sqlite_with_stored_version(tag, &bound.to_string());
        assert_eq!(
            storage.schema_ledger_version_for(KIT),
            Ok(SchemaLedgerVersion::Version(bound)),
            "a stored {bound} is Version({bound})"
        );
        assert_eq!(
            storage.current_schema_version_for(KIT),
            Ok(bound),
            "a stored {bound} reads {bound}"
        );
    }
}

/// One past each i32 bound, stored as INTEGER, is the out-of-range
/// `BackendError` on both reads: never truncated, never 0.
#[test]
fn sqlite_ledger_version_outside_i32_is_an_error_on_both_reads() {
    let below = i64::from(i32::MIN) - 1;
    let above = i64::from(i32::MAX) + 1;
    for (tag, value) in [("slv_sqlite_below_i32", below), ("slv_sqlite_above_i32", above)] {
        let (_dir, _path, storage) = sqlite_with_stored_version(tag, &value.to_string());
        assert_eq!(
            storage.schema_ledger_version_for(KIT),
            Err(out_of_i32_range(value)),
            "a stored {value} is outside i32"
        );
        assert_eq!(
            storage.current_schema_version_for(KIT),
            Err(out_of_i32_range(value)),
            "a stored {value} is never truncated or read as 0"
        );
    }
}

/// An open over a ledger row whose INTEGER version is outside i32 is refused
/// with the out-of-range error, and the row keeps its stored integer.
#[test]
fn sqlite_open_over_out_of_i32_version_is_refused_and_leaves_the_row() {
    let below = i64::from(i32::MIN) - 1;
    let above = i64::from(i32::MAX) + 1;
    let cases = [("slv_sqlite_open_below_i32", below), ("slv_sqlite_open_above_i32", above)];
    for (tag, value) in cases {
        let (_dir, path, storage) = sqlite_with_stored_version(tag, &value.to_string());
        assert_eq!(
            storage.open(&schema_with_t(1)),
            Err(out_of_i32_range(value)),
            "an open over a stored {value} must be refused"
        );
        assert_eq!(
            raw_ledger_row(&path),
            (value.to_string(), "integer".to_string()),
            "the refused open leaves the stored {value} unchanged"
        );
    }
}

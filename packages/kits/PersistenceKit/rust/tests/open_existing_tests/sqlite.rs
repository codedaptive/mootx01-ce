// codechi:test zit

use crate::common::sqlite_at::sqlite_at;
use crate::common::ScratchDir;
use persistence_kit::error::StorageError;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::Storage;
use super::support::*;
use super::support_registration::*;
use super::support_assertions::*;

#[test]
fn sqlite_open_existing_ledger_missing_refuses_version_one() {
    let dir = ScratchDir::new("oex_missing_ledger");
    let path = dir.file("estate.sqlite");
    let reader = sqlite_at(&path);
    let raw = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        .unwrap().unwrap();
    raw.execute_batch(LEGACY_DDL).unwrap();
    let before = sqlite_table_names(&path);
    let schema = SchemaDeclaration::new("k", 1, vec![legacy_table()]);
    assert_eq!(reader.open_existing(&schema), Err(StorageError::StorageLayoutRequiresMigration {
        stored_version: 0,
        current_version: 1,
    }));
    assert_eq!(sqlite_table_names(&path), before, "no ledger is created");
}

#[test]
fn sqlite_open_existing_ledger_missing_refuses_empty_version_zero_without_a_table() {
    let dir = ScratchDir::new("oex_missing_ledger_zero");
    let path = dir.file("estate.sqlite");
    let reader = sqlite_at(&path);
    assert_eq!(reader.open_existing(&SchemaDeclaration::new("k", 0, vec![])), Err(StorageError::StorageLayoutRequiresMigration {
        stored_version: 0,
        current_version: 1,
    }));
    assert!(sqlite_table_names(&path).is_empty());
}

#[test]
fn sqlite_open_existing_ledger_unknown_kit_reads_zero() {
    let reader = sqlite_scratch("oex_unknown_kit");
    reader.open(&stamp_legacy(3)).unwrap();
    assert_eq!(reader.open_existing(&SchemaDeclaration::new("unknown", 0, vec![])), Ok(()));
}

#[test]
fn sqlite_open_existing_ledger_corrupt_version_returns_read_error() {
    let dir = ScratchDir::new("oex_corrupt_ledger");
    let path = dir.file("estate.sqlite");
    let reader = sqlite_at(&path);
    let raw = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        .unwrap().unwrap();
    raw.execute_batch(
        "CREATE TABLE _storagekit_migrations (kit_id TEXT PRIMARY KEY, version INTEGER); \
         INSERT INTO _storagekit_migrations VALUES ('k', 'not-an-integer'); \
         INSERT INTO _storagekit_migrations VALUES ('persistence-kit-layout', 1)",
    ).unwrap();
    let result = reader.open_existing(&SchemaDeclaration::new("k", 1, vec![]));
    assert!(matches!(&result, Err(StorageError::BackendError { underlying })
        if underlying.contains("version") && underlying.contains("not an integer")),
        "a non-missing-table ledger read error must propagate, got {result:?}");
}

#[test]
fn sqlite_open_existing_ledger_view_reads_as_missing_ledger() {
    let dir = ScratchDir::new("oex_ledger_view");
    let path = dir.file("estate.sqlite");
    let reader = sqlite_at(&path);
    let raw = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE)
        .unwrap().unwrap();
    raw.execute_batch(
        "CREATE VIEW _storagekit_migrations AS SELECT 'k' AS kit_id, 1 AS version",
    ).unwrap();
    assert_eq!(reader.open_existing(&SchemaDeclaration::new("k", 1, vec![])), Err(StorageError::StorageLayoutRequiresMigration {
        stored_version: 0,
        current_version: 1,
    }));
}


#[test]
fn sqlite_open_existing_registers_a_raw_table_without_ddl_or_a_catalog_change() {
    let dir = ScratchDir::new("oex_sqlite_raw_table");
    let path = dir.file("estate.sqlite");
    write_legacy_estate(&sqlite_at(&path));
    let before = sqlite_table_names(&path);

    let reader = sqlite_at(&path);
    reader.open_existing(&legacy_at(3)).expect("the frozen declaration registers read-only");

    assert_eq!(
        sqlite_table_names(&path),
        before,
        "open_existing must change no table in the catalog"
    );
    assert_body_decodes_as_text(&reader);
}

#[test]
fn sqlite_open_existing_refuses_a_ledger_at_another_version() {
    let storage = sqlite_scratch("oex_sqlite_ledger");
    assert_ledger_mismatch_refused(&*storage);
}

#[test]
fn sqlite_open_existing_refuses_a_declared_table_the_estate_lacks() {
    let storage = sqlite_scratch("oex_sqlite_missing");
    assert_missing_table_refused(&*storage);
}

#[test]
fn sqlite_open_existing_refuses_a_column_whose_type_differs() {
    let storage = sqlite_scratch("oex_sqlite_type");
    assert_column_type_mismatch_refused(&*storage);
}

#[test]
fn sqlite_open_existing_keeps_the_first_registration_of_a_table_another_kit_owns() {
    let storage = sqlite_scratch("oex_sqlite_cross");
    assert_cross_kit_registration_follows_the_backend_rule(&*storage, true);
}

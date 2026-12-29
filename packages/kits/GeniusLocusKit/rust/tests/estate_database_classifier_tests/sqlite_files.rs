// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::estate_database_classifier::{
    classify, classify_existing_sqlite, sqlite_file, EstateDatabaseState,
};
use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatStore, EstateFormatVersion};
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::{SchemaLedgerVersion, Storage};

use crate::scratch::ScratchDir;

use super::support::{assert_storage_refusal, foreign_sqlite_file, sqlite_storage, DB, NOW};

#[test]
fn a_failed_catalog_read_is_storage_never_new() {
    let scratch = ScratchDir::new("classify-catalog-fault");
    let storage = sqlite_storage(&scratch.path().join(DB));
    storage.fail_next_catalog_read_for_test();
    assert!(matches!(classify(&storage), Err(EstateFormatError::Storage(_))));
    storage.fail_next_catalog_read_for_test();
    assert!(matches!(classify_existing_sqlite(&storage), Err(EstateFormatError::Storage(_))));
}

#[test]
fn an_absent_sqlite_path_and_a_zero_length_file_are_new() {
    let scratch = ScratchDir::new("classify-sqlite-new");
    let path = scratch.path().join(DB);
    assert!(matches!(sqlite_file(&path), Ok(Some(_))), "an absent path is new");
    assert!(!path.exists(), "the classification created nothing");
    std::fs::write(&path, b"").expect("zero-length file");
    assert!(matches!(sqlite_file(&path), Ok(Some(_))), "a zero-length file is new (R-38)");
    assert_eq!(std::fs::metadata(&path).expect("stat").len(), 0, "and is still empty");
}

#[test]
fn a_non_empty_sqlite_file_without_a_ledger_is_not_an_estate() {
    let scratch = ScratchDir::new("classify-sqlite-foreign");
    let path = scratch.path().join(DB);
    foreign_sqlite_file(&path);
    assert_eq!(sqlite_file(&path), Ok(None), "a non-empty file is opened, not created over");
    let storage = sqlite_storage(&path);
    assert_eq!(classify_existing_sqlite(&storage), Ok(EstateDatabaseState::NotAnEstate));
    assert_eq!(
        storage.schema_ledger_version_for("GLKEstateFormat"),
        Ok(SchemaLedgerVersion::Absent),
        "the classification wrote no ledger"
    );
}

#[test]
fn an_initialized_sqlite_estate_without_a_stamp_is_migration_required_and_a_stamp_reads_back() {
    let scratch = ScratchDir::new("classify-sqlite-initialized");
    let path = scratch.path().join(DB);
    drop(SqliteDrawerStore::from_path(&path.display().to_string(), NOW, None, 5.0).expect("open the estate"));
    assert_eq!(sqlite_file(&path), Ok(None));
    let storage = Arc::new(sqlite_storage(&path));
    assert_eq!(classify_existing_sqlite(storage.as_ref()), Ok(EstateDatabaseState::MigrationRequired));
    EstateFormatStore::new(Arc::clone(&storage) as Arc<dyn Storage>)
        .stamp(EstateFormatVersion::V1_17, NOW)
        .expect("stamp");
    assert_eq!(
        classify_existing_sqlite(storage.as_ref()),
        Ok(EstateDatabaseState::Stamped(EstateFormatVersion::V1_17))
    );
}

#[test]
fn a_directory_at_the_database_path_is_refused_with_no_token() {
    let scratch = ScratchDir::new("classify-sqlite-dir");
    let path = scratch.path().join(DB);
    std::fs::create_dir(&path).expect("directory at the database path");
    assert_storage_refusal(sqlite_file(&path), "is a directory");
    assert_eq!(std::fs::read_dir(&path).expect("list").count(), 0, "nothing was written into it");
}

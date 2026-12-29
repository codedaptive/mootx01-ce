use std::path::Path;
use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use mootx01_cli::test_support::schema_step_fixtures::{create_estate, reserve12_fixture, sqlite};
use persistence_kit::storage::Storage;

pub fn historical_estate(path: &Path) {
    create_estate(path).unwrap();
    let storage: Arc<dyn Storage> = Arc::new(sqlite(path));
    EstateFormatStore::new(storage).stamp(EstateFormatVersion::CURRENT, 1_700_000_000_123).unwrap();
    let connection = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    assert_eq!(connection.execute("UPDATE glk_estate_format SET major = 1, minor = 18 WHERE id = 'estate-format'", []).unwrap(), 1);
}

pub fn historical_reserve12_estate(path: &Path) {
    std::fs::copy(reserve12_fixture(), path).unwrap();
    let connection = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    connection.execute_batch("DROP TABLE _storagekit_audit;").unwrap();
    drop(connection);
    historical_estate(path);
}

pub fn stored_format(path: &Path) -> (i64, i64) {
    let connection = persistence_kit::sqlite_open_v2(path, rusqlite::OpenFlags::default()).unwrap().unwrap();
    connection.query_row("SELECT major, minor FROM glk_estate_format WHERE id = 'estate-format'", [], |row| Ok((row.get(0)?, row.get(1)?))).unwrap()
}

//! Joins GLK classification with a real PersistenceKit SQLite file (S-513).
//! The existing CLI integration twin covers the upgrade's schema-step refusal;
//! this test covers classify on an opened non-empty file with no tables.
//! Swift twin: TablelessSQLiteClassificationTests.nonEmptyTablelessSQLiteIsNotAnEstate.

extern crate sqlcipher;

use std::sync::Arc;

use genius_locus_kit::estate_database_classifier::{
    classify, classify_existing_sqlite, sqlite_file, EstateDatabaseState,
};
use genius_locus_kit::estate_format::EstateFormatStore;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SchemaLedgerVersion, SqliteStorage, Storage};

#[test]
fn non_empty_tableless_sqlite_is_not_an_estate() {
    let root = std::env::temp_dir().join(format!("glk-tableless-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir(&root).expect("create disposable fixture directory");
    // Clean the owned directory even when an assertion panics, without hiding a cleanup error.
    let outcome = std::panic::catch_unwind(|| {
        let path = root.join("estate.sqlite");
        {
            let connection = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
                .expect("SQLite initialization")
                .expect("create header-only fixture");
            connection.execute_batch("PRAGMA user_version = 7").expect("write a database header without tables");
            connection.close().expect("close header-only fixture");
        }
        assert!(std::fs::metadata(&path).expect("stat fixture").len() > 0,
            "the fixture must not be a zero-byte new database");
        assert_eq!(sqlite_file(&path).expect("classify path before open"), None,
            "a non-empty path must not mint a new-database token");

        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 },
        )).expect("open real PersistenceKit SQLite storage"));
        assert!(storage.has_no_tables().expect("read fixture tables"), "the fixture must have no tables");
        assert_eq!(storage.schema_ledger_version_for("GLKEstateFormat").expect("read fixture ledger"),
            SchemaLedgerVersion::Absent);

        assert_eq!(classify(storage.as_ref()).expect("classify real SQLite storage"), EstateDatabaseState::NotAnEstate,
            "an opened non-empty SQLite file never becomes new merely because it has no tables");
        assert_eq!(classify_existing_sqlite(storage.as_ref()).expect("classify existing SQLite"),
            EstateDatabaseState::NotAnEstate);

        assert!(storage.has_no_tables().expect("read tables after classification"), "classification must create no table");
        assert_eq!(storage.schema_ledger_version_for("GLKEstateFormat").expect("read ledger after classification"),
            SchemaLedgerVersion::Absent, "classification must create no ledger");
        assert_eq!(EstateFormatStore::new(Arc::clone(&storage)).read_if_present().expect("read estate format"),
            None, "classification must create no estate-format stamp");
        storage.close().expect("close real SQLite storage");
    });
    std::fs::remove_dir_all(&root).expect("remove disposable tableless SQLite fixture");
    if let Err(failure) = outcome {
        std::panic::resume_unwind(failure);
    }
}

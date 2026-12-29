// codechi:test rit
use std::sync::Arc;

use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SchemaLedgerVersion, Storage};
use uuid::Uuid;

use crate::scratch::ScratchDir;

use super::support::{SqliteConfiguredMemoryStorage, NOW};

#[test]
fn a_sqlite_storage_with_no_tables_is_not_an_estate_never_new() {
    let scratch = ScratchDir::new("classify-sqlite-no-tables");
    let storage = SqliteConfiguredMemoryStorage {
        inner: Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
        configuration: EstateConfiguration::new(
            Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: scratch.path().join("absent.sqlite").display().to_string(),
                busy_timeout_secs: 5.0,
            },
        ),
    };
    assert_eq!(classify(&storage), Ok(EstateDatabaseState::NotAnEstate));
}

#[test]
fn a_never_opened_in_memory_storage_is_new_and_the_read_creates_nothing() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    assert!(matches!(classify(&storage), Ok(EstateDatabaseState::New(_))));
    assert_eq!(
        storage.schema_ledger_version_for("GLKEstateFormat"),
        Ok(SchemaLedgerVersion::Absent),
        "the classification wrote no ledger"
    );
}

#[test]
fn an_in_memory_storage_a_store_opened_without_a_stamp_is_migration_required() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let _store = InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).expect("drawer store");
    assert_eq!(classify(storage.as_ref()), Ok(EstateDatabaseState::MigrationRequired));
    assert_eq!(
        EstateFormatStore::new(Arc::clone(&storage) as Arc<dyn Storage>).read_if_present(),
        Ok(None),
        "the classification wrote no stamp"
    );
}

#[test]
fn a_stamped_storage_reads_its_stamp() {
    for version in [EstateFormatVersion::V1_17, EstateFormatVersion::CURRENT] {
        let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
        let _store = InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).expect("drawer store");
        EstateFormatStore::new(Arc::clone(&storage) as Arc<dyn Storage>).stamp(version, NOW).expect("stamp");
        assert_eq!(classify(storage.as_ref()), Ok(EstateDatabaseState::Stamped(version)));
    }
}

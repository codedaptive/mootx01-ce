use super::open_locus_kit_current;
use locus_kit::error::LocusKitError;
use locus_kit::schema::{KIT_ID, SCHEMA_VERSION};
use persistence_kit::{inmemory::InMemoryStorage, SchemaDeclaration, Storage, StorageError};

fn opens_current_or_preserves_owner_error(stored: Option<i32>, frozen: bool, expected: Result<(), String>) {
    let storage = InMemoryStorage::with_estate(uuid::Uuid::nil());
    if let Some(version) = stored {
        // Only the ledger is needed: both version refusals precede table access.
        storage.open(&SchemaDeclaration::new(KIT_ID, version, vec![])).unwrap();
    }
    let result = open_locus_kit_current(&storage, frozen).map_err(|cause| cause.to_string());
    assert_eq!(result, expected);
    if result.is_ok() {
        assert_eq!(storage.current_schema_version_for(KIT_ID), Ok(SCHEMA_VERSION));
    }
}

// Give each row its own Rust test result and filter.
macro_rules! row {
    ($name:ident, $stored:expr, $frozen:expr, $expected:expr) => {
        #[test]
        fn $name() {
            opens_current_or_preserves_owner_error($stored, $frozen, $expected);
        }
    };
}

row!(fresh_creates_current_schema, None, false, Ok(()));
row!(older_ledger_requires_migration, Some(1), false,
    Err(LocusKitError::MigrationRequired { stored: 1, required: 25 }.to_string()));
row!(frozen_empty_store_requires_migration, None, true,
    Err(LocusKitError::MigrationRequired { stored: 0, required: 25 }.to_string()));
// A newer ledger reaches PersistenceKit, which refuses a downgrade. Its text must be bare.
row!(newer_ledger_preserves_storage_error, Some(SCHEMA_VERSION + 1), false,
    Err(StorageError::SchemaMismatch { expected: SCHEMA_VERSION, actual: SCHEMA_VERSION + 1 }.to_string()));

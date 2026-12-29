// codechi:test rit
use genius_locus_kit::estate_database_classifier::{classify, classify_existing_sqlite, EstateDatabaseState};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{SchemaLedgerVersion, Storage};
use uuid::Uuid;

#[test]
fn classify_refuses_an_in_memory_database_with_tables_and_no_ledger_as_not_an_estate() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    storage.blob_store().put("foreign", b"preserve").expect("materialize a blob table");
    assert_eq!(storage.schema_ledger_version_for("GLKEstateFormat"), Ok(SchemaLedgerVersion::Absent));
    assert_eq!(classify(&storage), Ok(EstateDatabaseState::NotAnEstate));
    assert_eq!(storage.blob_store().get("foreign"), Ok(Some(b"preserve".to_vec())));
}

#[test]
fn classify_existing_sqlite_refuses_a_database_with_no_ledger_even_with_no_tables() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    assert_eq!(classify_existing_sqlite(&storage), Ok(EstateDatabaseState::NotAnEstate));
}

#[test]
fn classify_mints_new_for_an_empty_database() {
    let memory = InMemoryStorage::with_estate(Uuid::new_v4());
    assert!(matches!(classify(&memory), Ok(EstateDatabaseState::New(_))));
}

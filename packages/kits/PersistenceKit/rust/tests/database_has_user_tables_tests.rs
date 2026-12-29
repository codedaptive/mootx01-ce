use crate::common::{sqlite_at::sqlite_at, ScratchDir};
use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration};
use persistence_kit::{sqlite_open_v2, BackendConfiguration, EstateConfiguration, Storage};
use uuid::Uuid;

fn new_inmemory() -> InMemoryStorage {
    InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory))
}

#[test]
fn database_has_user_tables_in_memory_before_and_after_open() {
    let storage = new_inmemory();
    assert_eq!(storage.database_has_user_tables(), Ok(false));
    storage.open(&SchemaDeclaration::new("tx", 1, vec![])).unwrap();
    assert_eq!(storage.database_has_user_tables(), Ok(true));
}

#[test]
fn database_has_user_tables_in_memory_counts_dataset_without_open() {
    let storage = new_inmemory();
    let schema = DatasetSchema {
        columns: vec![ColumnDeclaration::text("v")],
        primary_key_column: None,
    };
    storage.dataset_store().unwrap().create_dataset(Uuid::new_v4(), &schema, &[]).unwrap();
    assert_eq!(storage.database_has_user_tables(), Ok(true));
}

#[test]
fn database_has_user_tables_sqlite_before_and_after_open() {
    let dir = ScratchDir::new("user_tables_sqlite");
    let storage = sqlite_at(&dir.file("estate.sqlite"));
    assert_eq!(storage.database_has_user_tables(), Ok(false));
    storage.open(&SchemaDeclaration::new("tx", 1, vec![])).unwrap();
    assert_eq!(storage.database_has_user_tables(), Ok(true));
    storage.close().unwrap();
}

#[test]
fn database_has_user_tables_sqlite_counts_empty_table_without_open() {
    let dir = ScratchDir::new("user_tables_raw");
    let path = dir.file("estate.sqlite");
    sqlite_open_v2(&path, rusqlite::OpenFlags::default()).unwrap().unwrap()
        .execute_batch("CREATE TABLE raw_empty (id INTEGER PRIMARY KEY)").unwrap();
    let storage = sqlite_at(&path);
    assert_eq!(storage.database_has_user_tables(), Ok(true));
    storage.close().unwrap();
}

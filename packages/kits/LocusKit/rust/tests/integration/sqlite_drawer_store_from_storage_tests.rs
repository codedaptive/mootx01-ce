use crate::scratch::ScratchDir;
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::error::LocusKitError;
use persistence_kit::storage::{BackendConfiguration, EstateConfiguration};
use persistence_kit::{install_key_path, Column, SqliteStorage, StorageError, StoragePredicate, TypedValue};
use std::collections::BTreeSet;
use std::path::Path;
use std::sync::Arc;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;
const FIRST: &str = "00000000-0000-4000-8000-000000000001";
const SECOND: &str = "00000000-0000-4000-8000-000000000002";

fn config(path: &str) -> EstateConfiguration {
    EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: path.to_string(),
        busy_timeout_secs: 5.0,
    })
}

fn drawer(id: &str, content: &str) -> Drawer {
    Drawer::new(id, content, "test-parent", "test", NOW, "test-v1")
}

fn names(path: &Path) -> BTreeSet<std::ffi::OsString> {
    std::fs::read_dir(path).unwrap().map(|entry| entry.unwrap().file_name()).collect()
}

#[test]
fn from_storage_activated_reads_and_writes_without_creating_a_key() {
    let scratch = ScratchDir::new("from-storage-active");
    let path = scratch.file("estate.sqlite");
    let original = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap();
    original.add_drawer(&drawer(FIRST, "first drawer"), NOW).unwrap();
    let identity = original.read_manifest().unwrap().estate_uuid;
    assert!(!identity.is_empty());
    drop(original);
    assert!(!install_key_path(scratch.path()).exists());

    let storage = SqliteStorage::admit(config(&path)).unwrap().unwrap();
    storage.activate().unwrap();
    let store = SqliteDrawerStore::from_storage(Arc::new(storage), NOW, None, false).unwrap();
    assert_eq!(store.get_drawer(FIRST).unwrap().unwrap().content, "first drawer");
    assert_eq!(store.read_manifest().unwrap().estate_uuid, identity);
    store.add_drawer(&drawer(SECOND, "second drawer"), NOW).unwrap();
    assert_eq!(store.get_drawer(SECOND).unwrap().unwrap().content, "second drawer");
    drop(store);
    assert!(!install_key_path(scratch.path()).exists());
}

#[test]
fn from_storage_frozen_reads_and_refuses_writes_without_changing_file() {
    let scratch = ScratchDir::new("from-storage-frozen");
    let path = scratch.file("estate.sqlite");
    let original = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap();
    original.add_drawer(&drawer(FIRST, "first drawer"), NOW).unwrap();
    let identity = original.read_manifest().unwrap().estate_uuid;
    drop(original);
    let before = std::fs::read(&path).unwrap();

    let storage = SqliteStorage::admit(config(&path)).unwrap().unwrap();
    storage.activate_frozen().unwrap();
    let store = SqliteDrawerStore::from_storage(Arc::new(storage), NOW, None, true).unwrap();
    assert_eq!(store.get_drawer(FIRST).unwrap().unwrap().content, "first drawer");
    assert_eq!(store.read_manifest().unwrap().estate_uuid, identity);
    let result = store.add_drawer(&drawer(SECOND, "refused drawer"), NOW);
    assert!(matches!(result, Err(LocusKitError::Storage(StorageError::BackendError { ref underlying }))
        if underlying.contains("frozen storage refuses writes")), "{result:?}");
    drop(store);
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[test]
fn from_storage_frozen_refuses_an_estate_without_identity() {
    let scratch = ScratchDir::new("from-storage-no-identity");
    let path = scratch.file("estate.sqlite");
    let original = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap();
    let predicate = StoragePredicate::Eq(Column::new("manifest", "key"), TypedValue::Text("estate_uuid".into()));
    assert_eq!(original.storage().unwrap().row_store().delete("manifest", &predicate).unwrap(), 1);
    drop(original);

    let storage = SqliteStorage::admit(config(&path)).unwrap().unwrap();
    storage.activate_frozen().unwrap();
    let result = SqliteDrawerStore::from_storage(Arc::new(storage), NOW, None, true);
    assert!(matches!(result, Err(LocusKitError::DatabaseUnavailable(ref message))
        if message == "frozen estate has no persisted identity"));
}

#[test]
fn from_storage_frozen_keeps_install_key_and_folder_contents() {
    let scratch = ScratchDir::new("from-storage-keyed");
    let path = scratch.file("estate.sqlite");
    let key_path = install_key_path(scratch.path());
    std::fs::write(&key_path, [42u8; 32]).unwrap();
    let original = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap();
    original.add_drawer(&drawer(FIRST, "keyed drawer"), NOW).unwrap();
    drop(original);
    let key_before = std::fs::read(&key_path).unwrap();
    let names_before = names(scratch.path());

    let storage = SqliteStorage::admit(config(&path)).unwrap().unwrap();
    storage.activate_frozen().unwrap();
    let store = SqliteDrawerStore::from_storage(Arc::new(storage), NOW, None, true).unwrap();
    assert_eq!(store.get_drawer(FIRST).unwrap().unwrap().content, "keyed drawer");
    drop(store);
    assert_eq!(std::fs::read(&key_path).unwrap(), key_before);
    let allowed: BTreeSet<std::ffi::OsString> = BTreeSet::from(["estate.sqlite-wal".into(), "estate.sqlite-shm".into()]);
    assert!(names(scratch.path()).difference(&names_before).all(|name| allowed.contains(name)));
}

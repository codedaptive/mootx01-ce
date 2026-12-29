// codechi:test rit
use super::FactDerivationBindingStore;
use super::test_support::{side_kit_ids, sqlite_at, Recording, NOW};
use crate::drawer_store::DrawerStore;
use crate::drawer_store_inmemory::{DrawerStoreCore, InMemoryDrawerStore};
use crate::drawer_store_sqlite::SqliteDrawerStore;
use crate::fact_enumeration::FactCanonicalValueStore;
use crate::recall_rating::{RecallRating, RECALL_RATINGS_TABLE};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{Storage, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;
use uuid::Uuid;
use crate::test_scratch::ScratchDir;

#[test]
fn a_reopened_estate_attaches_every_side_declaration() {
    let dir = ScratchDir::new("declared-side-schemas");
    let path = dir.file("estate.sqlite");
    {
        let first = SqliteDrawerStore::from_path(&path, NOW, None, 5.0).expect("first open");
        first.upsert_recall_ratings(&[RecallRating::new("drawer-1", 1.5, 3, "2026-10-28T00:00:00Z")])
            .expect("write a rating");
    }
    {
        let side = sqlite_at(&path);
        side.open(&FactDerivationBindingStore::schema_declaration()).expect("open bindings");
        side.open(&FactCanonicalValueStore::schema_declaration()).expect("open canonical values");
        side.close().unwrap();
    }
    let recording = Recording::over(sqlite_at(&path));
    let store = InMemoryDrawerStore::with_dyn_storage(recording.clone(), NOW, None).expect("reopen");
    let attached = recording.attached();
    for kit in side_kit_ids() {
        assert!(attached.contains(&kit), "open_existing for {kit}; got {attached:?}");
    }
    let ratings = store.recall_ratings(&["drawer-1"]).expect("read ratings");
    assert_eq!(ratings.len(), 1, "the rating reads back");
    assert_eq!(ratings[0].drawer_id, "drawer-1");
    assert_eq!(ratings[0].contests, 3);
}

#[test]
fn a_bare_estate_attaches_no_side_declaration() {
    let dir = ScratchDir::new("declared-side-schemas");
    let recording = Recording::over(sqlite_at(&dir.file("bare.sqlite")));
    InMemoryDrawerStore::with_dyn_storage(recording.clone(), NOW, None).expect("a bare estate opens");
    let attached = recording.attached();
    for kit in side_kit_ids() {
        assert!(!attached.contains(&kit), "no open_existing for {kit}; got {attached:?}");
    }
}

#[test]
fn recall_ratings_are_created_on_fresh_open_without_migrating_on_upsert() {
    let storage = Recording::over(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())));
    let store = DrawerStoreCore::open_over(storage.clone(), NOW, None, false).unwrap();
    assert!(storage.table_exists(RECALL_RATINGS_TABLE).unwrap());
    assert_eq!(storage.current_schema_version_for("GLKRecallRatings").unwrap(), 1);
    let rating = RecallRating::new("drawer-1", 1.5, 3, "2026-10-28T00:00:00Z");
    store.upsert_recall_ratings(std::slice::from_ref(&rating)).unwrap();
    assert_eq!(store.recall_ratings(&["drawer-1"]).unwrap(), [rating]);
    assert!(storage.migrations().is_empty());
}

#[test]
fn frozen_open_and_read_leave_absent_recall_ratings_absent() {
    let storage = Recording::over(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())));
    crate::schema::open_current(storage.as_ref(), false).unwrap();
    storage.row_store().insert("manifest", BTreeMap::from([
        ("key".into(), TypedValue::Text("estate_uuid".into())),
        ("value".into(), TypedValue::Text(Uuid::new_v4().to_string())),
    ])).unwrap();
    assert!(!storage.table_exists(RECALL_RATINGS_TABLE).unwrap());
    let store = DrawerStoreCore::open_over(storage.clone(), NOW, None, true).unwrap();
    assert!(store.recall_ratings(&["drawer-1"]).unwrap().is_empty());
    assert!(!storage.table_exists(RECALL_RATINGS_TABLE).unwrap());
    assert_eq!(storage.current_schema_version_for("GLKRecallRatings").unwrap(), 0);
    assert!(storage.migrations().is_empty());
}

#[test]
fn populated_open_and_upsert_do_not_create_absent_recall_ratings() {
    let storage = Recording::over(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())));
    crate::schema::open_current(storage.as_ref(), false).unwrap();
    assert!(!storage.has_no_tables().unwrap());
    assert_eq!(storage.current_schema_version_for("GLKRecallRatings").unwrap(), 0);
    let store = DrawerStoreCore::open_over(storage.clone(), NOW, None, false).unwrap();
    assert!(!storage.table_exists(RECALL_RATINGS_TABLE).unwrap());
    let rating = RecallRating::new("drawer-1", 1.5, 3, "2026-10-28T00:00:00Z");
    assert_eq!(store.upsert_recall_ratings(&[rating]), Err(crate::error::LocusKitError::Storage(
        persistence_kit::StorageError::InvalidQuery {
            detail: "upsert: table recall_ratings not found".into(),
        },
    )));
    assert_eq!(storage.current_schema_version_for("GLKRecallRatings").unwrap(), 0);
    assert!(!storage.table_exists(RECALL_RATINGS_TABLE).unwrap());
    assert!(storage.migrations().is_empty());
}

#[test]
fn current_drawer_store_does_not_probe_for_tables() {
    let base = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    crate::schema::open_current(base.as_ref(), false).unwrap();
    assert_eq!(base.current_schema_version_for("LocusKit").unwrap(), 25);
    let storage = Recording::over(base);
    DrawerStoreCore::open_over(storage.clone(), NOW, None, false).unwrap();
    assert_eq!(storage.has_no_tables_calls(), 0);
}

// codechi:test rit
//! `manifest_rows` guards its reads on LocusKit's schema-version ledger
//! (`current_schema_version_for`). PersistenceKit reads an absent ledger as 0,
//! so a SQLite storage that was never opened has no manifest: `exists` is false
//! and `values` reads empty. A storage opened with LocusKit's schema holding a
//! manifest row reads that row back through `values`.
//! Removal refuses typed identity keys without deleting any requested rows.

use std::collections::BTreeMap;
use std::sync::Arc;

use crate::scratch::ScratchDir;
use locus_kit::manifest_rows;
use persistence_kit::*;
use uuid::Uuid;

fn sqlite_at(path: &str) -> Arc<dyn Storage> {
    Arc::new(SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    )).expect("open sqlite storage"))
}

/// A never-opened SQLite storage has no ledger, which reads as 0: no manifest.
#[test]
fn an_unopened_storage_has_no_manifest() {
    let dir = ScratchDir::new("manifest-rows");
    let storage = sqlite_at(&dir.file("estate.sqlite"));
    assert_eq!(manifest_rows::exists(storage.as_ref()), Ok(false));
    assert_eq!(manifest_rows::values(storage.as_ref(), &|_| true), Ok(BTreeMap::new()));
    storage.close().unwrap();
}

/// A storage opened with LocusKit's schema reads its manifest row back.
#[test]
fn an_opened_storage_reads_its_manifest_row() {
    let dir = ScratchDir::new("manifest-rows");
    let storage = sqlite_at(&dir.file("estate.sqlite"));
    storage.open(&locus_kit::schema::schema()).expect("open LocusKit schema");
    storage.row_store().insert(manifest_rows::TABLE_NAME, BTreeMap::from([
        ("key".to_string(), TypedValue::Text("test.preference".into())),
        ("value".to_string(), TypedValue::Text("on".into())),
    ])).unwrap();
    assert_eq!(manifest_rows::exists(storage.as_ref()), Ok(true));
    let values = manifest_rows::values(storage.as_ref(), &|key| key == "test.preference").unwrap();
    assert_eq!(values, BTreeMap::from([("test.preference".to_string(), "on".to_string())]));
    storage.close().unwrap();
}

/// A removal containing a typed identity key refuses the whole list without deleting rows.
#[test]
fn removal_refuses_identity_and_removes_nothing() {
    use locus_kit::drawer_store::DrawerStore;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    use locus_kit::error::LocusKitError;
    use locus_kit::manifest::ManifestKey;

    const NOW: i64 = 1_790_000_000_000;
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    store.set_meta("consolidation", "off").unwrap();
    let storage = DrawerStore::storage(&store).unwrap();
    assert_eq!(ManifestKey::from_str("estate_uuid"), Some(ManifestKey::EstateUUID));
    let before = manifest_rows::values(storage.as_ref(), &|_| true).unwrap();
    assert!(before.contains_key("estate_uuid"));
    assert!(matches!(
        manifest_rows::remove(storage.as_ref(), &["consolidation".into(), "estate_uuid".into()]),
        Err(LocusKitError::InvalidContent(_))
    ));
    let after = manifest_rows::values(storage.as_ref(), &|_| true).unwrap();
    assert_eq!(after.get("consolidation").map(String::as_str), Some("off"));
    assert_eq!(after, before);
}

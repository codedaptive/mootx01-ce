// codechi:test rit
// Failures: a failed table write, a failed manifest removal and its rerun,
// and a table row whose value does not read as text.

use std::collections::BTreeMap;
use std::sync::Arc;
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use persistence_kit_schema_migrations::mint_schema_upgrade_admission;

use genius_locus_kit::estate_preference_table::{EstatePreferenceTable, EstateSettingKeys};
use genius_locus_kit_migrations::manifest_preference_fold::{self, ManifestPreferenceFoldReport};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};

use super::support::{sqlite_storage, LATER, NOW};

/// A fixture SQLite estate whose manifest holds two settings, with the table.
fn failing_fixture() -> (crate::scratch::ScratchDir, std::path::PathBuf) {
    let dir = crate::scratch::ScratchDir::new("meta-fold-fail");
    let path = dir.join("estate.sqlite");
    let store = SqliteDrawerStore::from_path(path.to_str().unwrap(), NOW, None, 5.0).unwrap();
    store.set_meta("consolidation", "off").unwrap();
    store.set_meta("fact_confidence_floor", "0.4").unwrap();
    EstatePreferenceTable::new(DrawerStore::storage(&store).unwrap()).ensure().unwrap();
    (dir, path)
}

fn exec(path: &std::path::Path, sql: &str) {
    persistence_kit::encryption::sqlite_open_v2(path, rusqlite::OpenFlags::default())
        .expect("SQLite initialisation refused")
        .unwrap()
        .execute_batch(sql)
        .unwrap();
}

fn settings_in_manifest(storage: &dyn Storage) -> BTreeMap<String, String> {
    locus_kit::manifest_rows::values(storage, &EstateSettingKeys::contains).unwrap()
}

#[test]
fn a_failed_table_write_leaves_the_manifest_unchanged() {
    let (_dir, path) = failing_fixture();
    exec(&path, "CREATE TRIGGER refuse_prefs BEFORE INSERT ON estate_preferences BEGIN SELECT RAISE(ABORT, 'refused'); END;");
    let storage = sqlite_storage(&path);
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    assert!(manifest_preference_fold::run(storage.as_ref(), Some(&mint_schema_upgrade_admission()), &EstatePreferenceTable::new(Arc::clone(&storage)), NOW).is_err());
    assert_eq!(settings_in_manifest(storage.as_ref()), BTreeMap::from([
        ("consolidation".to_string(), "off".to_string()), ("fact_confidence_floor".to_string(), "0.4".to_string())]));
    drop(storage);
}

#[test]
fn a_failed_manifest_removal_leaves_every_value_in_the_table_and_the_rerun_finishes() {
    let (_dir, path) = failing_fixture();
    exec(&path, "CREATE TRIGGER refuse_meta BEFORE DELETE ON manifest BEGIN SELECT RAISE(ABORT, 'refused'); END;");
    let storage = sqlite_storage(&path);
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    let table = EstatePreferenceTable::new(Arc::clone(&storage));
    assert!(manifest_preference_fold::run(storage.as_ref(), Some(&mint_schema_upgrade_admission()), &table, NOW).is_err());
    assert_eq!(table.setting("consolidation").unwrap().as_deref(), Some("off"));
    assert_eq!(table.setting("fact_confidence_floor").unwrap().as_deref(), Some("0.4"));
    drop(table);
    drop(storage);
    exec(&path, "DROP TRIGGER refuse_meta;");
    let storage = sqlite_storage(&path);
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    let rerun = manifest_preference_fold::run(storage.as_ref(), Some(&mint_schema_upgrade_admission()), &EstatePreferenceTable::new(Arc::clone(&storage)), LATER).unwrap();
    assert_eq!(rerun, ManifestPreferenceFoldReport {
        found: vec!["consolidation".into(), "fact_confidence_floor".into()], copied: vec![] });
    assert!(settings_in_manifest(storage.as_ref()).is_empty());
    drop(storage);
}

#[test]
fn a_table_row_whose_value_does_not_read_as_text_is_kept() {
    let store = InMemoryDrawerStore::new(NOW, None).unwrap();
    store.set_meta("consolidation", "off").unwrap();
    let storage = DrawerStore::storage(&store).unwrap();
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::CURRENT, NOW).unwrap();
    let table = EstatePreferenceTable::new(Arc::clone(&storage));
    table.ensure().unwrap();
    storage.row_store().upsert(EstatePreferenceTable::TABLE_NAME, BTreeMap::from([
        ("key".to_string(), TypedValue::Text("consolidation".into())),
        ("value".to_string(), TypedValue::Blob(vec![1, 2])),
        ("updated_at".to_string(), TypedValue::Text("2026-01-01T00:00:00Z".into())),
    ]), &["key".to_string()]).unwrap();
    let report = manifest_preference_fold::run(storage.as_ref(), Some(&mint_schema_upgrade_admission()), &table, NOW).unwrap();
    assert_eq!(report, ManifestPreferenceFoldReport { found: vec!["consolidation".into()], copied: vec![] });
    let predicate = StoragePredicate::Eq(Column::new(EstatePreferenceTable::TABLE_NAME, "key"), TypedValue::Text("consolidation".into()));
    let rows = storage.row_store().query(EstatePreferenceTable::TABLE_NAME, Some(&predicate), &[], None, None).unwrap();
    assert_eq!(rows.first().and_then(|row| row.get("value")), Some(&TypedValue::Blob(vec![1, 2])));
}

use crate::sqlite_layout_support::*;
use crate::support::*;
use persistence_kit::{Storage, StorageError};
use persistence_kit_schema_migrations::{
    mint_schema_upgrade_admission, repair_audit_chronology, upgrade_storage_layout,
    SchemaMigrationError, StorageLayoutUpgradeReport,
};

#[test]
fn sqlite_upgrade_storage_layout_brings_an_old_layout_current() {
    for (case, audit, layout_row) in OLD_LAYOUTS {
        let dir = ScratchDir::new("sll_migrate");
        let path = dir.file();
        seed_layout(&path, audit, layout_row);
        let storage = sqlite_at(&path);
        let admission = mint_schema_upgrade_admission();
        repair_audit_chronology(&storage, Some(&admission), 1_700_000_000_123).unwrap();
        let report = upgrade_storage_layout(&storage, Some(&admission)).expect("upgrade layout");
        assert_eq!(report, StorageLayoutUpgradeReport {
            from_version: 0, to_version: 1, archived_relations: Vec::new(),
        });
        assert_eq!(
            sqlite_query(&path, r#"SELECT "kit_id", CAST("version" AS TEXT) FROM "_storagekit_migrations" ORDER BY "kit_id""#),
            vec![("k".to_string(), "1".to_string()), ("persistence-kit-layout".to_string(), "1".to_string())],
            "{case}"
        );
        assert_eq!(
            sqlite_query(&path, r#"SELECT "kit_id", typeof("applied_at") FROM "_storagekit_migrations" ORDER BY "kit_id""#),
            vec![("k".to_string(), "text".to_string()), ("persistence-kit-layout".to_string(), "text".to_string())],
            "{case}"
        );
        assert_eq!(
            sqlite_query(
                &path,
                r#"SELECT 'not iso8601', CAST(count(*) AS TEXT) FROM "_storagekit_migrations"
                   WHERE "applied_at" NOT GLOB '[0-9][0-9][0-9][0-9]-[0-9][0-9]-[0-9][0-9]T[0-9][0-9]:[0-9][0-9]:[0-9][0-9].[0-9][0-9][0-9]Z'"#,
            ),
            vec![("not iso8601".to_string(), "0".to_string())],
            "{case}"
        );
        assert_eq!(
            sqlite_query(
                &path,
                r#"SELECT "name", "type" FROM pragma_table_info('_storagekit_audit')
                   WHERE "name" IN ('reason', 'physical_time', 'logical_count', 'node_id') ORDER BY "name""#,
            ),
            vec![
                ("logical_count".to_string(), "INTEGER".to_string()),
                ("node_id".to_string(), "INTEGER".to_string()),
                ("physical_time".to_string(), "INTEGER".to_string()),
                ("reason".to_string(), "TEXT".to_string()),
            ],
            "{case}"
        );
    }
}

#[test]
fn second_upgrade_storage_layout_writes_nothing() {
    let dir = ScratchDir::new("sll_double");
    let path = dir.file();
    let storage = sqlite_at(&path);
    storage.open(&kit()).unwrap();
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
    let observer = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap().unwrap();
    observer.execute_batch("DELETE FROM _storagekit_migrations WHERE kit_id='persistence-kit-layout'").unwrap();
    let old = sqlite_snapshot(&observer);
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).unwrap();
    let first = sqlite_snapshot(&observer);
    let before = file_bytes(&path);
    assert_ne!(first, old);
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).unwrap();
    assert_eq!(sqlite_snapshot(&observer), first);
    assert_eq!(file_bytes(&path), before);
}

#[test]
fn pre_ledger_store_requires_upgrade() {
    let dir = ScratchDir::new("sll_pre_ledger");
    let path = dir.file();
    sqlite_raw(&path).execute_batch(SHORT_NAME_AUDIT).unwrap();
    let storage = sqlite_at(&path);
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).unwrap();
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
}

#[test]
fn not_a_persistence_kit_store_is_refused_and_not_stamped() {
    let dir = ScratchDir::new("sll_foreign");
    let path = dir.file();
    let raw = sqlite_raw(&path);
    raw.execute_batch("CREATE TABLE unrelated(id INTEGER); INSERT INTO unrelated VALUES(42)").unwrap();
    let storage = sqlite_at(&path);
    let before = sqlite_snapshot(&raw);
    assert_eq!(upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())),
        Err(SchemaMigrationError::Storage(StorageError::NotAPersistenceKitStore { location: path })));
    assert_eq!(sqlite_snapshot(&raw), before);
}

#[test]
fn layout_upgrade_leaves_legacy_timestamps_to_repair() {
    let dir = ScratchDir::new("sll_timestamp");
    let path = dir.file();
    sqlite_old_layout(&path);
    let storage = sqlite_at(&path);
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).unwrap();
    assert_eq!(sqlite_query(&path,
        "SELECT typeof(applied_at), CAST(applied_at AS TEXT) FROM _storagekit_migrations WHERE kit_id='k'"),
        vec![("integer".to_string(), "1700000000000".to_string())]);
}

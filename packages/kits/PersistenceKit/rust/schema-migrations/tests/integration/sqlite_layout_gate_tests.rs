use crate::support::*;
use persistence_kit::Storage;
use persistence_kit_schema_migrations::{
    mint_schema_upgrade_admission, repair_audit_chronology, upgrade_storage_layout,
    StorageLayoutUpgradeReport,
};

#[test]
fn current_estate_refuses_epoch_now() {
    use persistence_kit::{Storage, StorageError};
    use persistence_kit_schema_migrations::SchemaMigrationError;
    let dir = ScratchDir::new("repair_current_epoch");
    let storage = sqlite_at(&dir.file());
    storage.open(&kit()).unwrap();
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
    assert_eq!(repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), 0),
        Err(SchemaMigrationError::Storage(StorageError::InvalidConfiguration {
            reason: "audit chronology repair now must not format to the epoch sentinel".into(),
        })));
}

#[test]
fn sqlite_upgrade_leaves_empty_file_new() {
    let dir = ScratchDir::new("layout_empty");
    let path = dir.file();
    let storage = sqlite_at(&path);
    let report = upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).unwrap();
    assert_eq!(report, StorageLayoutUpgradeReport {
        from_version: 0, to_version: 0, archived_relations: vec![],
    });
    assert_eq!(sqlite_raw(&path).query_row(
        "SELECT count(*) FROM sqlite_master WHERE type='table'", [], |row| row.get::<_, i64>(0),
    ).unwrap(), 0);
    storage.open(&kit_with_table()).unwrap();
    assert_eq!(storage.table_exists(KIT_TABLE), Ok(true));
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
}

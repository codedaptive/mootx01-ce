use crate::support::*;
use persistence_kit::test_support::BlockHandleOnlyStorage;
use persistence_kit::Storage;
use std::sync::Arc;
use persistence_kit_schema_migrations::{
    mint_schema_upgrade_admission, repair_audit_chronology, upgrade_storage_layout,
    AuditChronologyRepairReport, SchemaMigrationError, SchemaUpgradeNotAdmitted,
    StorageLayoutUpgradeReport,
};

#[test]
fn current_store_runs_no_step() {
    let dir = ScratchDir::new("layout_current");
    let path = dir.file();
    let storage = sqlite_at(&path);
    storage.open(&kit_with_table()).unwrap();
    let before = file_bytes(&path);
    let admission = mint_schema_upgrade_admission();
    let (report, upgrade_statements) = storage
        .record_statements(|| upgrade_storage_layout(&storage, Some(&admission)))
        .unwrap();
    assert_eq!(report.unwrap(),
        StorageLayoutUpgradeReport { from_version: 1, to_version: 1, archived_relations: vec![] });
    let (repair, repair_statements) = storage
        .record_statements(|| repair_audit_chronology(&storage, Some(&admission), 1_700_000_000_123))
        .unwrap();
    assert_eq!(repair.unwrap(), AuditChronologyRepairReport { rows_repaired: 0, rebuilt_indexes: vec![] });
    for statements in [upgrade_statements, repair_statements] {
        assert_reads_only_the_layout_ledger(&statements, "_storagekit_migrations", "sqlite_master");
    }
    assert_eq!(file_bytes(&path), before);
}

#[test]
fn refuses_without_admission_sqlite() {
    let dir = ScratchDir::new("layout_refused");
    let path = dir.file();
    sqlite_old_layout(&path);
    let storage = sqlite_at(&path);
    let before = file_bytes(&path);
    let error = upgrade_storage_layout(&storage, None).unwrap_err();
    assert_eq!(error, SchemaMigrationError::NotAdmitted(SchemaUpgradeNotAdmitted));
    assert!(error.to_string().contains("run mootx01 upgrade"));
    assert_eq!(file_bytes(&path), before);
    let error = repair_audit_chronology(&storage, None, 1_700_000_000_123).unwrap_err();
    assert_eq!(error, SchemaMigrationError::NotAdmitted(SchemaUpgradeNotAdmitted));
    assert!(error.to_string().contains("run mootx01 upgrade"));
    assert_eq!(file_bytes(&path), before);
}

#[test]
fn old_estate_upgraded_then_blob_put_and_get_succeed() {
    let dir = ScratchDir::new("layout_blob");
    let path = dir.file();
    sqlite_old_layout(&path);
    let storage = sqlite_at(&path);
    let backend: &dyn Storage = &storage;
    let report = upgrade_storage_layout(backend, Some(&mint_schema_upgrade_admission())).unwrap();
    assert_eq!(report, StorageLayoutUpgradeReport {
        from_version: 0, to_version: 1, archived_relations: vec![],
    });
    assert_eq!(backend.current_schema_version_for("persistence-kit-layout"), Ok(1));
    let blobs = storage.blob_store();
    blobs.put("upgrade", &[0, 17, 255]).unwrap();
    assert_eq!(blobs.get("upgrade").unwrap(), Some(vec![0, 17, 255]));
}

#[test]
fn wrapped_sqlite_runs_layout_hop() {
    let dir = ScratchDir::new("layout_wrapped");
    let path = dir.file();
    sqlite_old_layout(&path);
    let storage = BlockHandleOnlyStorage::new(Arc::new(sqlite_at(&path)));
    let backend: &dyn Storage = &storage;
    let report = upgrade_storage_layout(backend, Some(&mint_schema_upgrade_admission())).unwrap();
    assert_eq!(report, StorageLayoutUpgradeReport {
        from_version: 0, to_version: 1, archived_relations: vec![],
    });
    assert_eq!(backend.current_schema_version_for("persistence-kit-layout"), Ok(1));
    let blobs = backend.blob_store();
    blobs.put("upgrade", &[0, 17, 255]).unwrap();
    assert_eq!(blobs.get("upgrade").unwrap(), Some(vec![0, 17, 255]));
}

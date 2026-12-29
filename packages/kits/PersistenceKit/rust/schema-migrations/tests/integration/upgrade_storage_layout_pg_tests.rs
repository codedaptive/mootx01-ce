use super::pg_layout_snapshot::pg_snapshot;
use crate::support::{
    assert_reads_only_the_layout_ledger, kit, kit_with_table, pg_at, pg_client, pg_old_layout,
    pg_seed_audit, pg_state,
};
use persistence_kit::pg_test_support::TestDatabase;
use persistence_kit::test_support::record_postgres_statements;
use persistence_kit::Storage;
use persistence_kit_schema_migrations::{
    mint_schema_upgrade_admission, upgrade_storage_layout, SchemaMigrationError,
    SchemaUpgradeNotAdmitted, StorageLayoutUpgradeReport,
};

const ESTATE_ID_SCHEMA: &str = "pk_0123456789abcdef0123456789abcdef";

#[test]
fn current_store_runs_no_step() {
    let Some(db) = TestDatabase::from_env("migration_current") else { return };
    let storage = pg_at(db.url());
    storage.open(&kit_with_table()).unwrap();
    pg_seed_audit(db.url());
    let before = pg_snapshot(db.url());
    let admission = mint_schema_upgrade_admission();
    let (report, statements) = record_postgres_statements(|| upgrade_storage_layout(&storage, Some(&admission)));
    assert_eq!(report.unwrap(),
        StorageLayoutUpgradeReport { from_version: 1, to_version: 1, archived_relations: vec![] });
    assert_reads_only_the_layout_ledger(&statements, "_storagekit_meta", "pg_catalog");
    assert_eq!(pg_snapshot(db.url()), before);
}

#[test]
fn refuses_without_admission_postgres() {
    let Some(db) = TestDatabase::from_env("migration_refused") else { return };
    pg_old_layout(db.url());
    let storage = pg_at(db.url());
    let before = pg_state(db.url());
    let error = upgrade_storage_layout(&storage, None).unwrap_err();
    assert_eq!(error, SchemaMigrationError::NotAdmitted(SchemaUpgradeNotAdmitted));
    assert!(error.to_string().contains("run mootx01 upgrade"));
    assert_eq!(pg_state(db.url()), before);
}

#[test]
fn old_estate_upgraded_then_blob_put_and_get_succeed() {
    let Some(db) = TestDatabase::from_env("layout_blob") else { return };
    pg_old_layout(db.url());
    pg_client(db.url()).batch_execute(r#"DROP TABLE "moot"."_storagekit_blobs""#).unwrap();
    let storage = pg_at(db.url());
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
fn archive_leaves_an_empty_estate_new() {
    let Some(db) = TestDatabase::from_env("layout_archive_empty_estate") else { return };
    pg_client(db.url()).batch_execute(&format!(
        r#"CREATE SCHEMA "{ESTATE_ID_SCHEMA}"; CREATE TABLE "{ESTATE_ID_SCHEMA}"."items" (id int)"#
    )).unwrap();
    let storage = pg_at(db.url());
    let report = upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).unwrap();
    assert_eq!((report.from_version, report.to_version), (0, 0));
    let moved: Vec<_> = report.archived_relations.iter()
        .map(|relation| (relation.source_schema.as_str(), relation.source_name.as_str())).collect();
    assert_eq!(moved, vec![(ESTATE_ID_SCHEMA, "items")]);
    assert_eq!(storage.has_no_tables(), Ok(true));
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(0));
    storage.open(&kit()).unwrap();
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
}

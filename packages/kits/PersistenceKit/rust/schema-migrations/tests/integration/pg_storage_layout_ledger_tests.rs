use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, upgrade_storage_layout};
use persistence_kit::pg_test_support::TestDatabase;
use super::pg_layout_snapshot::pg_snapshot;
use super::pg_support::*;
use persistence_kit::{Storage, StorageError};
use persistence_kit_schema_migrations::SchemaMigrationError;

#[test]
fn second_upgrade_storage_layout_writes_nothing() {
    let Some(db) = TestDatabase::from_env("pg_layout_double") else { return };
    let storage = pg_at(db.url());
    storage.open(&kit()).unwrap();
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
    pg_client(db.url()).batch_execute("DELETE FROM moot._storagekit_meta WHERE key='schema_version:persistence-kit-layout'").unwrap();
    let old = pg_snapshot(db.url());
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).unwrap();
    let first = pg_snapshot(db.url());
    assert_ne!(first, old);
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
    let report = upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).unwrap();
    assert_eq!((report.from_version, report.to_version), (1, 1));
    assert!(report.archived_relations.is_empty());
    assert_eq!(pg_snapshot(db.url()), first);
}

#[test]
fn pre_ledger_store_requires_upgrade() {
    let Some(db) = TestDatabase::from_env("pg_layout_pre_ledger") else { return };
    let storage = pg_at(db.url());
    storage.open(&kit()).unwrap();
    pg_client(db.url()).batch_execute("DROP TABLE moot._storagekit_meta").unwrap();
    let before = pg_snapshot(db.url());
    assert_eq!(storage.open(&kit()), Err(StorageError::StorageLayoutRequiresMigration { stored_version: 0, current_version: 1 }));
    assert_eq!(pg_snapshot(db.url()), before);
    upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())).unwrap();
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(1));
}

#[test]
fn not_a_persistence_kit_store_is_refused_and_not_stamped() {
    let Some(db) = TestDatabase::from_env("pg_layout_foreign") else { return };
    pg_client(db.url()).batch_execute("CREATE SCHEMA IF NOT EXISTS moot; CREATE TABLE moot.unrelated(id int); INSERT INTO moot.unrelated VALUES(42)").unwrap();
    let storage = pg_at(db.url());
    let before = pg_snapshot(db.url());
    let expected = persistence_kit::error::StorageError::NotAPersistenceKitStore { location: "schema moot".into() };
    assert_eq!(expected.to_string(), "not a PersistenceKit store: schema moot holds tables but no PersistenceKit schema ledger and no _storagekit_audit table; nothing was written");
    assert_eq!(upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())), Err(SchemaMigrationError::Storage(expected)));
    assert_eq!(pg_snapshot(db.url()), before);
}

#[test]
fn public_ledger_does_not_identify_a_store_in_moot() {
    let Some(db) = TestDatabase::from_env("pg_layout_public_ledger") else { return };
    let mut raw = pg_client(db.url());
    raw.batch_execute(
        "CREATE SCHEMA IF NOT EXISTS moot;
         CREATE TABLE moot.unrelated(id int);
         CREATE TABLE public._storagekit_meta(key text PRIMARY KEY, value text NOT NULL);
         INSERT INTO public._storagekit_meta VALUES ('schema_version:persistence-kit-layout', '1')",
    ).unwrap();
    let storage = pg_at(db.url());
    let before = pg_snapshot(db.url());
    let refusal = StorageError::NotAPersistenceKitStore { location: "schema moot".into() };
    assert_eq!(upgrade_storage_layout(&storage, Some(&mint_schema_upgrade_admission())), Err(SchemaMigrationError::Storage(refusal)));
    assert_eq!(pg_snapshot(db.url()), before);
    assert!(raw.query_one("SELECT to_regclass('moot._storagekit_meta') IS NULL", &[]).unwrap().get::<_, bool>(0));
}

mod no_backend_storage;

use crate::migrate_schema_contract_support::{assert_hop, open_v1_with_row, schema_v2, version_and_score};
use no_backend_storage::NoBackendStorage;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::test_support::BlockHandleOnlyStorage;
use persistence_kit::{Storage, StorageError, STORAGE_LAYOUT_VERSION};
use persistence_kit_schema_migrations::{
    migrate_schema, mint_schema_upgrade_admission, upgrade_storage_layout, SchemaMigrationError,
    SchemaUpgradeNotAdmitted, StorageLayoutUpgradeReport,
};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use uuid::Uuid;

#[test]
fn upgrade_layout_admission_precedes_backend_and_changes_nothing() {
    let storage = NoBackendStorage {
        inner: InMemoryStorage::with_estate(Uuid::new_v4()),
        migrate_calls: AtomicUsize::new(0),
    };
    open_v1_with_row(&storage);
    let before = storage.row_store().query("contract_items", None, &[], None, None).unwrap()
        .into_iter().map(|row| row.values).collect::<Vec<_>>();
    let backend: &dyn Storage = &storage;
    assert_eq!(
        upgrade_storage_layout(backend, None),
        Err(SchemaMigrationError::NotAdmitted(SchemaUpgradeNotAdmitted)),
    );
    assert_eq!(storage.migrate_calls.load(Ordering::SeqCst), 0);
    assert_eq!(version_and_score(&storage), (1, None));
    assert_eq!(storage.row_store().query("contract_items", None, &[], None, None).unwrap()
        .into_iter().map(|row| row.values).collect::<Vec<_>>(), before);
}

#[test]
fn upgrade_layout_without_backend_is_feature_gated_and_changes_nothing() {
    let storage = NoBackendStorage {
        inner: InMemoryStorage::with_estate(Uuid::new_v4()),
        migrate_calls: AtomicUsize::new(0),
    };
    open_v1_with_row(&storage);
    let before = storage.row_store().query("contract_items", None, &[], None, None).unwrap()
        .into_iter().map(|row| row.values).collect::<Vec<_>>();
    let backend: &dyn Storage = &storage;
    assert_eq!(
        upgrade_storage_layout(backend, Some(&mint_schema_upgrade_admission())),
        Err(SchemaMigrationError::Storage(StorageError::FeatureGated { feature: "migrateSchema".into() })),
    );
    assert_eq!(storage.migrate_calls.load(Ordering::SeqCst), 0);
    assert_eq!(version_and_score(&storage), (1, None));
    assert_eq!(storage.row_store().query("contract_items", None, &[], None, None).unwrap()
        .into_iter().map(|row| row.values).collect::<Vec<_>>(), before);
}

#[test]
fn upgrade_layout_empty_inmemory_is_current_without_writing() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    assert_eq!(storage.has_no_tables(), Ok(true));
    let backend: &dyn Storage = &storage;
    assert_eq!(
        upgrade_storage_layout(backend, Some(&mint_schema_upgrade_admission())),
        Ok(StorageLayoutUpgradeReport {
            from_version: STORAGE_LAYOUT_VERSION,
            to_version: STORAGE_LAYOUT_VERSION,
            archived_relations: vec![],
        }),
    );
    assert_eq!(storage.has_no_tables(), Ok(true));
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(0));
}

#[test]
fn upgrade_layout_forwarding_wrapper_preserves_inmemory_data() {
    let storage = BlockHandleOnlyStorage::new(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())));
    open_v1_with_row(&storage);
    let before = storage.row_store().query("contract_items", None, &[], None, None).unwrap()
        .into_iter().map(|row| row.values).collect::<Vec<_>>();
    let backend: &dyn Storage = &storage;
    assert_eq!(
        upgrade_storage_layout(backend, Some(&mint_schema_upgrade_admission())),
        Ok(StorageLayoutUpgradeReport {
            from_version: STORAGE_LAYOUT_VERSION,
            to_version: STORAGE_LAYOUT_VERSION,
            archived_relations: vec![],
        }),
    );
    assert_eq!(version_and_score(&storage), (1, None));
    assert_eq!(storage.current_schema_version_for("persistence-kit-layout"), Ok(0));
    assert_eq!(storage.row_store().query("contract_items", None, &[], None, None).unwrap()
        .into_iter().map(|row| row.values).collect::<Vec<_>>(), before);
}

#[test]
fn migrate_schema_without_admission_refuses_and_changes_nothing() {
    let storage = InMemoryStorage::with_estate(Uuid::new_v4());
    open_v1_with_row(&storage);
    assert_eq!(
        migrate_schema(&storage, &schema_v2(), None),
        Err(SchemaMigrationError::NotAdmitted(SchemaUpgradeNotAdmitted)),
    );
    assert_eq!(version_and_score(&storage), (1, None));
}

#[test]
fn migrate_schema_on_a_conformer_without_backend_is_feature_gated() {
    let storage = NoBackendStorage {
        inner: InMemoryStorage::with_estate(Uuid::new_v4()),
        migrate_calls: AtomicUsize::new(0),
    };
    open_v1_with_row(&storage);
    assert_eq!(
        migrate_schema(&storage, &schema_v2(), Some(&mint_schema_upgrade_admission())),
        Err(SchemaMigrationError::Storage(StorageError::FeatureGated { feature: "migrateSchema".into() })),
    );
    assert_eq!(storage.migrate_calls.load(Ordering::SeqCst), 0);
    assert_eq!(version_and_score(&storage), (1, None));
}

#[test]
fn migrate_schema_hops_inmemory() {
    assert_hop(&InMemoryStorage::with_estate(Uuid::new_v4()));
}

#[test]
fn migrate_schema_refusals_inmemory() {
    crate::migrate_schema_contract_support::assert_admitted_refusals(&InMemoryStorage::with_estate(Uuid::new_v4()));
}

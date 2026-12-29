// codechi:test rit
//! The status reads create nothing, a current-format estate keeps its corpus lane lit, and a
//! legacy estate keeps it dark until migrated.

use std::sync::Arc;

use corpus_kit_providers::default_ensemble;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{SharedContentMigrationExt, SharedContentMigrationStore};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;

use super::legacy_estate::make_legacy_estate;
use super::support::NOW;

/// The status reads are read-only: on an estate that never ran the
/// migration (no record table) they report "not started" and do not create
/// the record table. The Swift twin asserts the same plus the migration
/// ledger row count.
#[test]
fn status_reads_do_not_create_the_record_table() {
    let mut coord = EstateCoordinator::new();
    let backing = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&backing), NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("scm-status"), 0, 100)
        .expect("open");
    let storage: Arc<dyn Storage> = backing;
    assert!(
        storage
            .row_store()
            .count("glk_shared_content_migration", None)
            .is_err(),
        "the open path does not create the record table"
    );

    assert_eq!(coord.shared_content_migration_state(&handle), None);
    let status = coord.shared_content_reclaim_status(&handle);
    assert_eq!(status.state, None);
    assert_eq!(status.estimated_reclaimable_bytes, None);
    assert_eq!(status.reclaimed_bytes, None);

    assert!(
        storage
            .row_store()
            .count("glk_shared_content_migration", None)
            .is_err(),
        "the status reads did not create the record table"
    );
}

#[test]
fn current_format_without_migration_record_does_not_dark_attached_corpus() {
    let backing = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    for declaration in corpus_kit::attached_component_declarations()
        .into_iter()
        .chain([corpus_kit::attached_declaration()])
    {
        backing.migrate(&declaration).expect("install current attached schema");
    }
    genius_locus_kit::estate_format::EstateFormatStore::new(backing.clone())
        .stamp(
            genius_locus_kit::estate_format::EstateFormatVersion::CURRENT,
            NOW,
        )
        .expect("stamp current format");
    let storage: Arc<dyn Storage> = backing;

    assert!(!EstateCoordinator::shared_content_lane_must_stay_dark(
        &storage, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), None
    ).unwrap());
    assert!(
        SharedContentMigrationStore::new(storage)
            .load()
            .expect("read optional migration record")
            .is_none(),
        "current-format estates do not need a historical migration record"
    );
}

#[test]
fn legacy_estate_keeps_corpus_lane_dark_until_migrated() {
    let mut est = make_legacy_estate(&["Dark lane drawer."], false, false);
    assert!(EstateCoordinator::shared_content_lane_must_stay_dark(
        &est.storage,
        Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()),
        None
    ).unwrap());
    est.coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("migration");
    assert!(!EstateCoordinator::shared_content_lane_must_stay_dark(
        &est.storage,
        Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()),
        None
    ).unwrap());
}

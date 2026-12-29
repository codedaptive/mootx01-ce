// codechi:test rit
//! Refusals before any destructive step: the training budget, an unstamped or malformed format,
//! a stamp below the compiled floor or from the future, and an orphaned legacy source.

use std::sync::Arc;

use corpus_kit_providers::default_ensemble;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{
    SharedContentMigrationError, SharedContentMigrationExt, SharedContentMigrationState,
    SharedContentTrainingCapacity,
};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;

use super::legacy_estate::make_legacy_estate;
use super::support::NOW;

#[test]
fn training_capacity_refuses_before_destructive_budget() {
    let required = SharedContentTrainingCapacity::required_bytes(98_118);
    assert!(required > 24 * 1_024 * 1_024 * 1_024);
    assert!(matches!(
        SharedContentTrainingCapacity::require_with_budget(98_118, 24 * 1_024 * 1_024 * 1_024,),
        Err(SharedContentMigrationError::InsufficientTrainingCapacity { .. })
    ));
    SharedContentTrainingCapacity::require_with_budget(2_000, 4 * 1_024 * 1_024 * 1_024)
        .expect("2k fixture fits 4 GiB budget");
}

#[test]
fn estate_format_distinguishes_unstamped_from_registered_missing_row() {
    use genius_locus_kit::estate_format::{EstateFormatError, EstateFormatStore};

    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let store = EstateFormatStore::new(Arc::clone(&storage));
    assert_eq!(store.read_if_present().unwrap(), None);
    storage
        .migrate(&EstateFormatStore::schema_declaration())
        .expect("register format schema without its singleton");
    assert!(matches!(
        store.read_if_present(),
        Err(EstateFormatError::Storage(_))
    ));
}

#[test]
fn below_compiled_floor_refuses_before_legacy_deletion() {
    let mut est = make_legacy_estate(&["below-floor estate remains untouched"], false, true);
    genius_locus_kit::estate_format::EstateFormatStore::new(Arc::clone(&est.storage))
        .stamp(
            genius_locus_kit::estate_format::EstateFormatVersion { major: 0, minor: 9 },
            NOW,
        )
        .expect("stamp below-floor fixture");
    let result = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble());
    assert!(matches!(
        result,
        Err(SharedContentMigrationError::BelowCompiledFloor { .. })
    ));
    assert_eq!(est.storage.row_store().count("chunks", None).unwrap(), 1);
}

#[test]
fn future_format_refuses_before_migration_schema_or_legacy_deletion() {
    let mut est = make_legacy_estate(&["future-format estate remains untouched"], false, true);
    genius_locus_kit::estate_format::EstateFormatStore::new(Arc::clone(&est.storage))
        .stamp(
            genius_locus_kit::estate_format::EstateFormatVersion { major: 2, minor: 0 },
            NOW,
        )
        .expect("stamp future-format fixture");
    let result = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble());
    assert!(matches!(
        result,
        Err(SharedContentMigrationError::UnsupportedFuture { .. })
    ));
    assert_eq!(est.storage.row_store().count("chunks", None).unwrap(), 1);
    assert_eq!(
        est.storage
            .current_schema_version_for("GLKSharedContentMigration")
            .unwrap(),
        0
    );
}

#[test]
// slow: make_legacy_estate captures source text through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn malformed_registered_format_fails_closed_before_destructive_work() {
    let mut est = make_legacy_estate(&["malformed-format estate remains untouched"], false, true);
    genius_locus_kit::estate_format::EstateFormatStore::new(Arc::clone(&est.storage))
        .stamp(
            genius_locus_kit::estate_format::EstateFormatVersion::CURRENT,
            NOW,
        )
        .expect("stamp current-format fixture");
    persistence_kit::encryption::sqlite_open_v2(&est.path, rusqlite::OpenFlags::default())
        .expect("SQLite initialisation refused")
        .expect("open raw probe")
        .execute(
            "UPDATE glk_estate_format SET major = 'malformed' WHERE id = 'estate-format'",
            [],
        )
        .expect("corrupt registered format row");

    let result = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble());
    assert!(matches!(
        result,
        Err(SharedContentMigrationError::StorageFailure {
            state: SharedContentMigrationState::Discovered,
            ..
        })
    ));
    assert_eq!(est.storage.row_store().count("chunks", None).unwrap(), 1);
    assert_eq!(
        est.storage
            .current_schema_version_for("GLKSharedContentMigration")
            .unwrap(),
        0
    );
}

#[test]
fn orphaned_legacy_source_stops_dark_before_any_deletion() {
    let mut est = make_legacy_estate(&["Content with a valid drawer."], true, true);
    let result = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble());
    assert!(matches!(
        result,
        Err(SharedContentMigrationError::OrphanedLegacySources { .. })
    ));
    assert_eq!(est.storage.row_store().count("chunks", None).unwrap(), 2);
    assert!(EstateCoordinator::shared_content_lane_must_stay_dark(
        &est.storage,
        Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()),
        None
    ).unwrap());
}

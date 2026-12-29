// codechi:test rit
//! The capsule on in-memory estates: the rows it deletes and keeps, idempotence, the pinned
//! format values, and an unregistered handle.

use std::sync::Arc;

use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{
    WholeRecordFloatVacuumMigrationError, WholeRecordFloatVacuumMigrationExt,
    WholeRecordFloatVacuumMigrationReport,
};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use super::support::{claim_lanes, graph_count, kind_count, make_estate, ordered_ids, read_stamp, NOW};

// ---------------------------------------------------------------------------
// §1 The float and graph rows go, the binary and span rows stay, V1_7 stamped
// ---------------------------------------------------------------------------

#[test]
fn v1_6_estate_loses_float_and_graph_rows_and_keeps_the_rest() {
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_6);
    assert_eq!(kind_count(&storage, 0), 2);
    assert_eq!(kind_count(&storage, 1), 2);
    assert_eq!(kind_count(&storage, 2), 2);
    assert_eq!(graph_count(&storage), 1);
    assert_eq!(claim_lanes(&storage), vec![0, 1]);
    let before = ordered_ids(&storage);
    assert_eq!(before, vec!["i1".to_string(), "i2".to_string()]);

    let report = coord
        .run_whole_record_float_vacuum_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("migration must succeed on a v1_6 estate");

    assert_eq!(
        report,
        WholeRecordFloatVacuumMigrationReport {
            float_rows: 2,
            graph_rows: 1,
            claims_released: 1,
            vacuumed: true,
            format: EstateFormatVersion::V1_7,
        }
    );
    assert_eq!(kind_count(&storage, 0), 2);
    assert_eq!(kind_count(&storage, 1), 0);
    assert_eq!(kind_count(&storage, 2), 2);
    assert_eq!(graph_count(&storage), 0);
    let pending = storage.row_store().query("glk_upgrade_pending", None, &[], None, None).unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].get("step"), Some(&persistence_kit::TypedValue::Text("whole-record-vacuum".into())));
    assert_eq!(claim_lanes(&storage), vec![0]);
    // The 1.6→1.7 capsule stamps V1_7; these assertions pin the capsule's own output,
    // not the chain's final stamp (which would be CURRENT after all capsules run).
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_7);
    assert_eq!(ordered_ids(&storage), before);
}

// ---------------------------------------------------------------------------
// §2 Idempotence
// ---------------------------------------------------------------------------

#[test]
fn capsule_is_idempotent() {
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_6);
    let first = coord.run_whole_record_float_vacuum_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    assert_eq!((first.float_rows, first.graph_rows, first.claims_released), (2, 1, 1));
    let second = coord.run_whole_record_float_vacuum_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap();
    assert_eq!(
        second,
        WholeRecordFloatVacuumMigrationReport {
            float_rows: 0,
            graph_rows: 0,
            claims_released: 0,
            vacuumed: true,
            format: EstateFormatVersion::V1_7,
        }
    );
    assert_eq!(kind_count(&storage, 0), 2);
    assert_eq!(kind_count(&storage, 2), 2);
    assert_eq!(claim_lanes(&storage), vec![0]);
    // The 1.6→1.7 capsule stamps V1_7 (not the chain's CURRENT).
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_7);
}

// ---------------------------------------------------------------------------
// §3 The format value is pinned
// ---------------------------------------------------------------------------

#[test]
fn format_values_are_pinned() {
    // The capsule stamps V1_7; later capsules carry the estate on to
    // `EstateFormatVersion::CURRENT`, which sits above V1_7.
    assert_eq!(EstateFormatVersion::V1_7, EstateFormatVersion { major: 1, minor: 7 });
    assert!(EstateFormatVersion::V1_6 < EstateFormatVersion::V1_7);
    assert!(EstateFormatVersion::V1_7 < EstateFormatVersion::CURRENT);
}

// ---------------------------------------------------------------------------
// §6 StorageUnavailable
// ---------------------------------------------------------------------------

#[test]
fn unregistered_handle_reports_storage_unavailable() {
    let coord = EstateCoordinator::new();
    let store = InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new");
    let mut staging = EstateCoordinator::new();
    let stranger = staging
        .open(
            Arc::new(store),
            OwnerCredentials::new("unregistered-owner"),
            0,
            100,
        )
        .expect("open in staging coord");
    let err = coord
        .run_whole_record_float_vacuum_migration(&stranger, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect_err("an unregistered handle must fail");
    assert!(matches!(err, WholeRecordFloatVacuumMigrationError::StorageUnavailable { .. }), "{err:?}");
}

#[test]
fn failed_float_delete_leaves_the_vacuum_mark_pending() {
    use crate::estate_format_write_log::CountingStorage;
    use genius_locus_kit::estate_format::EstateFormatStore;
    use persistence_kit::{inmemory::InMemoryStorage, TypedValue};

    let (storage, log) = CountingStorage::wrap(Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4())));
    let drawers = InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), NOW, None).unwrap();
    super::support::seed_rows(&storage);
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_6, NOW).unwrap();
    let mut coord = EstateCoordinator::new();
    let handle = coord.open(Arc::new(drawers), OwnerCredentials::new("delete-fault"), 0, 100).unwrap();
    log.clear();
    log.fail_delete("vectors");
    let error = coord.run_whole_record_float_vacuum_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW).unwrap_err();
    assert!(matches!(error, WholeRecordFloatVacuumMigrationError::VacuumFailed { .. }));
    let attempts = log.attempts();
    let mark = attempts.iter().position(|s| s == "upsert:glk_upgrade_pending").unwrap();
    let delete = attempts.iter().position(|s| s == "delete:vectors").unwrap();
    assert!(mark < delete);
    assert_eq!(kind_count(&storage, 1), 2);
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_6);
    let pending = storage.row_store().query("glk_upgrade_pending", None, &[], None, None).unwrap();
    assert_eq!(pending.len(), 1);
    assert_eq!(pending[0].get("step"), Some(&TypedValue::Text("whole-record-vacuum".into())));
}

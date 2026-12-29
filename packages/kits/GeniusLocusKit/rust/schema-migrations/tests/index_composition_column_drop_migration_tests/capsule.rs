// codechi:test rit
//! The capsule on in-memory estates: with and without a ledger row, idempotence, and an
//! unregistered handle.

use std::sync::Arc;

use corpus_kit::index_state_store::CorpusIndexStateStore;
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{
    IndexCompositionColumnDropMigrationError, IndexCompositionColumnDropMigrationExt,
    IndexCompositionColumnDropMigrationReport,
};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::TypedValue;

use super::support::{
    assert_row_intact_without_column, checkpoint_row, ledger_version, make_estate, read_stamp, NOW, POLICY,
};

// ---------------------------------------------------------------------------
// §1 Ledger at v3: the column goes, the row stays, V1_6 stamped
// ---------------------------------------------------------------------------

#[test]
fn v1_5_estate_with_ledger_row_drops_the_column() {
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_5, true);
    assert_eq!(ledger_version(&storage), 3);
    assert_eq!(
        checkpoint_row(&storage).get("composition_policy"),
        Some(&TypedValue::Text(POLICY.into()))
    );

    let report = coord
        .run_index_composition_column_drop_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("migration must succeed on a v1_5 estate");

    let expected_version = CorpusIndexStateStore::schema_declaration().version;
    assert_eq!(
        report,
        IndexCompositionColumnDropMigrationReport {
            checkpoint_schema_version: expected_version,
            format: EstateFormatVersion::V1_6,
        }
    );
    // The capsule alone stamps V1_6; the chain's 1.6 → 1.7 step stamps CURRENT.
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_6);
    assert_eq!(ledger_version(&storage), expected_version);
    assert_row_intact_without_column(&checkpoint_row(&storage));
}

// ---------------------------------------------------------------------------
// §2 No ledger row (composite shape): the ladder replays from 0
// ---------------------------------------------------------------------------

#[test]
fn v1_5_estate_without_ledger_row_drops_the_column() {
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_5, false);
    assert_eq!(ledger_version(&storage), 0);

    coord
        .run_index_composition_column_drop_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("migration must succeed without a checkpoint ledger row");

    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_6);
    assert_eq!(
        ledger_version(&storage),
        CorpusIndexStateStore::schema_declaration().version
    );
    assert_row_intact_without_column(&checkpoint_row(&storage));
}

// ---------------------------------------------------------------------------
// §3 Idempotence
// ---------------------------------------------------------------------------

#[test]
fn capsule_is_idempotent() {
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_5, true);
    let first = coord
        .run_index_composition_column_drop_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("first run");
    let second = coord
        .run_index_composition_column_drop_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("second run");
    assert_eq!(first, second);
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_6);
    assert_row_intact_without_column(&checkpoint_row(&storage));
}

// ---------------------------------------------------------------------------
// §4 StorageUnavailable
// ---------------------------------------------------------------------------

#[test]
fn unregistered_handle_returns_storage_unavailable() {
    let coord = EstateCoordinator::new();
    let store = InMemoryDrawerStore::new(NOW, None).expect("InMemoryDrawerStore::new");
    let mut staging = EstateCoordinator::new();
    let unregistered_handle = staging
        .open(
            Arc::new(store),
            OwnerCredentials::new("unregistered-owner"),
            0,
            100,
        )
        .expect("open in staging coord");
    let result = coord.run_index_composition_column_drop_migration(&unregistered_handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW);
    assert!(
        matches!(
            result,
            Err(IndexCompositionColumnDropMigrationError::StorageUnavailable { .. })
        ),
        "expected StorageUnavailable, got {result:?}"
    );
}

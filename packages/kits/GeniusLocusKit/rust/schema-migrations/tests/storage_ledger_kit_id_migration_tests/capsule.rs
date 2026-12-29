// codechi:test rit
//! The capsule on in-memory estates: rows move, idempotence, no rows, a conflict, and an
//! unregistered handle.
//! Past 150 lines: its five tests are the capsule's in-memory cases, one behaviour, just over the
//! limit.

use std::sync::Arc;

use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{
    StorageLedgerKitIdMigrationError, StorageLedgerKitIdMigrationExt, StorageLedgerKitIdMigrationReport,
    STORAGE_LEDGER_KIT_ID_RENAMES,
};
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::SchemaKitRenameOutcome;

use super::support::{make_estate, read_stamp, seed_ledger, version, NOW};

// ---------------------------------------------------------------------------
// §1 Core: the rows move, nothing else changes, V1_5 stamped
// ---------------------------------------------------------------------------

#[test]
fn v1_4_estate_rows_move_to_their_new_ids() {
    let pairs = STORAGE_LEDGER_KIT_ID_RENAMES;
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_4, true);
    seed_ledger(&storage, "Bystander", 9);
    let locus_before = version(&storage, "LocusKit");
    assert_eq!(version(&storage, pairs.vector_store.from), 6);
    assert_eq!(version(&storage, pairs.representation_claims.from), 1);
    assert_eq!(version(&storage, pairs.vector_store.to), 0);

    let report = coord
        .run_storage_ledger_kit_id_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("migration must succeed on a v1_4 estate");

    assert_eq!(
        report,
        StorageLedgerKitIdMigrationReport {
            vector_store: SchemaKitRenameOutcome::Renamed { version: 6 },
            representation_claims: SchemaKitRenameOutcome::Renamed { version: 1 },
        }
    );
    // The capsule's own stamp; the chain continues past it to CURRENT.
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_5);
    assert_eq!(version(&storage, pairs.vector_store.to), 6);
    assert_eq!(version(&storage, pairs.representation_claims.to), 1);
    assert_eq!(version(&storage, pairs.vector_store.from), 0);
    assert_eq!(version(&storage, pairs.representation_claims.from), 0);
    assert_eq!(version(&storage, "Bystander"), 9);
    assert_eq!(version(&storage, "LocusKit"), locus_before);
}

// ---------------------------------------------------------------------------
// §2 Idempotence
// ---------------------------------------------------------------------------

#[test]
fn capsule_is_idempotent() {
    let pairs = STORAGE_LEDGER_KIT_ID_RENAMES;
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_4, true);
    coord
        .run_storage_ledger_kit_id_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("first call must succeed");
    let second = coord
        .run_storage_ledger_kit_id_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("second call must be idempotent");
    assert_eq!(
        second,
        StorageLedgerKitIdMigrationReport {
            vector_store: SchemaKitRenameOutcome::NoRow,
            representation_claims: SchemaKitRenameOutcome::NoRow,
        }
    );
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_5);
    assert_eq!(version(&storage, pairs.vector_store.to), 6);
    assert_eq!(version(&storage, pairs.representation_claims.to), 1);
}

// ---------------------------------------------------------------------------
// §3 No vector rows: nothing created, still stamped
// ---------------------------------------------------------------------------

#[test]
fn estate_without_vector_rows_is_stamped_without_change() {
    let pairs = STORAGE_LEDGER_KIT_ID_RENAMES;
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_4, false);
    let report = coord
        .run_storage_ledger_kit_id_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("migration must succeed on an estate without vector rows");
    assert_eq!(
        report,
        StorageLedgerKitIdMigrationReport {
            vector_store: SchemaKitRenameOutcome::NoRow,
            representation_claims: SchemaKitRenameOutcome::NoRow,
        }
    );
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_5);
    assert_eq!(version(&storage, pairs.vector_store.to), 0);
    assert_eq!(version(&storage, pairs.vector_store.from), 0);
    assert_eq!(version(&storage, pairs.representation_claims.to), 0);
    assert_eq!(version(&storage, pairs.representation_claims.from), 0);
}

// ---------------------------------------------------------------------------
// §4 Rows under both ids are reported and left alone
// ---------------------------------------------------------------------------

#[test]
fn rows_under_both_ids_are_a_conflict_left_in_place() {
    let pairs = STORAGE_LEDGER_KIT_ID_RENAMES;
    let (coord, handle, storage) = make_estate(EstateFormatVersion::V1_4, true);
    seed_ledger(&storage, pairs.vector_store.to, 6);

    let report = coord
        .rewrite_storage_ledger_kit_ids(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()))
        .expect("rewrite must succeed");
    assert_eq!(
        report.vector_store,
        SchemaKitRenameOutcome::Conflict { old_version: 6, new_version: 6 }
    );
    assert_eq!(
        report.representation_claims,
        SchemaKitRenameOutcome::Renamed { version: 1 }
    );
    assert_eq!(version(&storage, pairs.vector_store.from), 6);
    assert_eq!(version(&storage, pairs.vector_store.to), 6);

    // The stamp still advances: the conflict is reported, never a refusal.
    coord
        .run_storage_ledger_kit_id_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("migration must succeed with a reported conflict");
    assert_eq!(read_stamp(&storage), EstateFormatVersion::V1_5);
}

// ---------------------------------------------------------------------------
// §5 StorageUnavailable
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
    let result = coord.run_storage_ledger_kit_id_migration(&unregistered_handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW);
    assert!(
        matches!(result, Err(StorageLedgerKitIdMigrationError::StorageUnavailable { .. })),
        "expected StorageUnavailable, got {result:?}"
    );
}

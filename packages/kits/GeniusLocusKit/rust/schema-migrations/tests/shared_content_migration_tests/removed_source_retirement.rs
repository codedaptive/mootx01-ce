// codechi:test rit
// Past 150 lines: its three tests are the one removed-source retirement behaviour; the attachment-
// failure test alone is 76 lines.

use std::sync::Arc;

use corpus_kit::removed_source_store::RemovedSourceStore;
use corpus_kit_providers::default_ensemble;
use genius_locus_kit_migrations::{
    SharedContentMigrationError, SharedContentMigrationExt, SharedContentMigrationState,
    SharedContentMigrationStore,
};
use persistence_kit::SchemaKitRenameOutcome;

use super::legacy_estate::{make_legacy_estate, make_legacy_estate_with_owner};
use super::support::{
    assert_no_removed_owner, assert_removed_owner_retained, close_sqlite_estate, reopen_sqlite_estate,
    MOVED_OWNER, NOW, REMOVED_OWNER,
};

// ── Removed-source retirement ──
//
// The retirement keeps the `removed_sources` table and its owner ledger row
// (kit `CorpusKitRemovedSources`) and clears the rows. Each test below pins one
// part of that contract through the public API.


#[test]
fn removed_source_retirement_retains_owner_table_and_clears_rows() {
    let mut est = make_legacy_estate(&["Removed source drawer for retirement."], false, true);
    RemovedSourceStore::new(Arc::clone(&est.storage))
        .mark_removed(&est.drawer_ids[0], NOW)
        .expect("seed a removed source");
    assert_eq!(
        est.storage
            .row_store()
            .count("removed_sources", None)
            .expect("seed count"),
        1
    );

    est.coord
        .set_shared_content_fault(Some(SharedContentMigrationState::LegacySchemaRetired));
    let interrupted =
        est.coord
            .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble());
    assert!(
        matches!(
            interrupted,
            Err(SharedContentMigrationError::InjectedFault { .. })
        ),
        "the fault after LegacySchemaRetired must interrupt"
    );
    assert_removed_owner_retained(&est.storage, "after the interrupted run");

    est.coord.set_shared_content_fault(None);
    let resumed = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("resume after the fault");
    assert_eq!(resumed.state, SharedContentMigrationState::ReclaimPending);
    assert_removed_owner_retained(&est.storage, "after the resume");
    assert!(
        !est.storage
            .table_exists("chunks")
            .expect("probe chunks"),
        "the legacy chunks table is still retired"
    );
    est.storage
        .open_existing(&RemovedSourceStore::schema_declaration())
        .expect("same-owner open_existing on the retained table");

    let repeat = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("repeat run");
    assert_eq!(repeat.state, SharedContentMigrationState::ReclaimPending);
    assert_removed_owner_retained(&est.storage, "after a repeat run");

    est.coord.close(&est.handle).expect("close the estate");
}

#[test]
fn removed_source_retirement_absent_table_is_not_created() {
    let mut est =
        make_legacy_estate_with_owner(&["Absent owner fixture drawer."], false, true, false);
    let path = est.path.clone();
    assert_no_removed_owner(&est.storage, "before the migration");

    let report = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("migration over an absent owner");
    assert_eq!(report.state, SharedContentMigrationState::ReclaimPending);
    assert_no_removed_owner(&est.storage, "after the migration");

    let rerun = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("rerun over an absent owner");
    assert_eq!(rerun.state, SharedContentMigrationState::ReclaimPending);
    assert_no_removed_owner(&est.storage, "after a rerun");

    close_sqlite_estate(est.coord, &est.handle, est.storage);
    let (coord, handle, storage) = reopen_sqlite_estate(&path);
    assert_no_removed_owner(&storage, "after a reopen");
    close_sqlite_estate(coord, &handle, storage);
}

#[test]
fn removed_source_retirement_attachment_failure_retries_without_phase_advance() {
    let mut est = make_legacy_estate(&["Attachment retry drawer."], false, true);
    RemovedSourceStore::new(Arc::clone(&est.storage))
        .mark_removed(&est.drawer_ids[0], NOW)
        .expect("seed a removed source");

    est.coord
        .set_shared_content_fault(Some(SharedContentMigrationState::LegacyDerivedCleared));
    let interrupted =
        est.coord
            .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble());
    assert!(
        matches!(
            interrupted,
            Err(SharedContentMigrationError::InjectedFault { .. })
        ),
        "the fault after LegacyDerivedCleared must interrupt"
    );

    // Move the owner's ledger row away through the public rename, so the
    // retirement's owner attachment cannot find its kit.
    assert_eq!(
        est.storage
            .rename_schema_kit(REMOVED_OWNER, MOVED_OWNER)
            .expect("move the owner ledger away"),
        SchemaKitRenameOutcome::Renamed { version: 1 }
    );
    let failed = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble());
    assert!(
        matches!(
            &failed,
            Err(SharedContentMigrationError::StorageFailure { .. })
        ),
        "a failed owner attachment must refuse with StorageFailure, got {failed:?}"
    );
    assert!(
        est.storage
            .table_exists("removed_sources")
            .expect("probe removed_sources"),
        "the owner table is retained across the failed attachment"
    );
    assert_eq!(
        est.storage
            .row_store()
            .count("removed_sources", None)
            .expect("count removed rows"),
        1,
        "the removed row is not cleared by the failed attachment"
    );
    let record = SharedContentMigrationStore::new(Arc::clone(&est.storage))
        .load()
        .expect("load record")
        .expect("record");
    assert_eq!(
        record.state,
        SharedContentMigrationState::LegacyDerivedCleared,
        "the failed attachment does not advance the phase"
    );

    assert_eq!(
        est.storage
            .rename_schema_kit(MOVED_OWNER, REMOVED_OWNER)
            .expect("restore the owner ledger"),
        SchemaKitRenameOutcome::Renamed { version: 1 }
    );
    let resumed = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("retry once the owner is restored");
    assert_eq!(resumed.state, SharedContentMigrationState::ReclaimPending);
    assert_removed_owner_retained(&est.storage, "after the retry");

    est.coord.close(&est.handle).expect("close the estate");
}

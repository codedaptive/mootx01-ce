// codechi:test rit
//! A fault after every state, or a missing or reordered cursor, resumes to the uninterrupted outcome.

use std::collections::BTreeMap;
use std::sync::Arc;

use corpus_kit_providers::default_ensemble;
use genius_locus_kit_migrations::{
    SharedContentMigrationError, SharedContentMigrationExt, SharedContentMigrationState,
    SharedContentMigrationStore,
};
use persistence_kit::database_inventory::capture_inventory;

use super::legacy_estate::{copy_legacy_estate, make_legacy_estate, LegacyEstate};
use super::support::NOW;

#[test]
// slow: seven checkpoint fault boundaries each resume a copied SQLite estate and compare its inventory with an uninterrupted rebuild.
fn fault_after_every_state_resumes_to_the_same_outcome() {
    let contents = ["Resume drawer one.", "Resume drawer two."];
    let LegacyEstate { mut coord, handle, storage, drawer_ids, path, scratch: _template_dir } =
        make_legacy_estate(&contents, false, true);
    coord.close(&handle).expect("close legacy template");
    storage.close().expect("close template storage");
    // Storage::close does not drop SQLite's connection; release every owner
    // before copying so the database, rather than its WAL, holds all rows.
    drop(coord);
    drop(storage);

    let mut reference = copy_legacy_estate(&path, &drawer_ids);
    let reference_report = reference
        .coord
        .run_shared_content_migration(&reference.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("reference run");
    let reference_inventory = capture_inventory(
        &reference.storage,
        &["vectors", "corpus_index_state"],
        &BTreeMap::new(),
    )
    .expect("reference inventory");

    let fault_states = [
        SharedContentMigrationState::Discovered,
        SharedContentMigrationState::CanonicalValidated,
        SharedContentMigrationState::LegacyInventoryCaptured,
        SharedContentMigrationState::LegacyDerivedCleared,
        SharedContentMigrationState::LegacySchemaRetired,
        SharedContentMigrationState::DrawerIndexRebuilt,
        SharedContentMigrationState::Verified,
    ];
    for fault in fault_states {
        let mut est = copy_legacy_estate(&path, &drawer_ids);
        est.coord.set_shared_content_fault(Some(fault));
        let interrupted =
            est.coord
                .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble());
        assert!(
            matches!(
                interrupted,
                Err(SharedContentMigrationError::InjectedFault { .. })
            ),
            "fault after {fault:?} must interrupt"
        );
        let resumed = est
            .coord
            .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
            .expect("resume");
        assert_eq!(
            resumed.state, reference_report.state,
            "fault after {fault:?} must resume to the reference state"
        );
        assert_eq!(
            resumed.legacy_chunk_count,
            reference_report.legacy_chunk_count
        );
        assert_eq!(
            resumed.rebuilt_content_count,
            reference_report.rebuilt_content_count
        );
        let inventory = capture_inventory(
            &est.storage,
            &["vectors", "corpus_index_state"],
            &BTreeMap::new(),
        )
        .expect("inventory");
        let counts: Vec<usize> = inventory.iter().map(|i| i.row_count).collect();
        let reference_counts: Vec<usize> =
            reference_inventory.iter().map(|i| i.row_count).collect();
        assert_eq!(
            counts, reference_counts,
            "fault after {fault:?}: row populations must match the uninterrupted run"
        );
    }
}

/// A rebuild interrupted mid-step leaves `LegacySchemaRetired` with a
/// checkpoint cursor. Two cursors the resume must survive, each written into
/// the record before resuming (nothing is indexed yet):
/// - an id that is no longer in the active list (its Drawer was retired or
///   emptied between the interruption and the resume);
/// - an id that is in the list, as a cursor written while the list had
///   another order would be: it marks the ids before it as done though they
///   were never indexed.
/// Both must reach the uninterrupted outcome with every Drawer indexed. Swift
/// twin: `resumeWithAMissingOrReorderedCursorCoversEveryDrawer`.
#[test]
fn resume_with_a_missing_or_reordered_cursor_covers_every_drawer() {
    let contents = ["Cursor drawer one.", "Cursor drawer two.", "Cursor drawer three."];
    for cursor_case in ["missing", "reordered"] {
        let mut est = make_legacy_estate(&contents, false, true);
        est.coord
            .set_shared_content_fault(Some(SharedContentMigrationState::LegacySchemaRetired));
        let interrupted =
            est.coord
                .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble());
        assert!(
            matches!(interrupted, Err(SharedContentMigrationError::InjectedFault { .. })),
            "{cursor_case}: the fault must interrupt"
        );
        est.coord.set_shared_content_fault(None);

        let store = SharedContentMigrationStore::new(Arc::clone(&est.storage));
        let mut record = store.load().expect("load record").expect("record");
        assert_eq!(record.state, SharedContentMigrationState::LegacySchemaRetired);
        record.rebuild_cursor = Some(if cursor_case == "missing" {
            "dd000000-0000-4000-8000-000000000009".to_string()
        } else {
            est.drawer_ids[1].clone()
        });
        store.save(&record, NOW).expect("save record");

        let resumed = est
            .coord
            .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
            .unwrap_or_else(|e| panic!("{cursor_case} cursor: resume failed: {e:?}"));
        assert_eq!(
            resumed.state,
            SharedContentMigrationState::ReclaimPending,
            "{cursor_case} cursor"
        );
        assert_eq!(resumed.rebuilt_content_count, contents.len(), "{cursor_case} cursor");
    }
}

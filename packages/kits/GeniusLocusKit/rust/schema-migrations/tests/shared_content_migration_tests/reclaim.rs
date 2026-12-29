// codechi:test rit
//! The physical reclaim: a large inventory is compacted before VACUUM, and a stranded
//! ReclaimPending estate completes on the next run.

use std::sync::Arc;

use corpus_kit_providers::default_ensemble;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{SharedContentMigrationExt, SharedContentMigrationState, SharedContentMigrationStore};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::OwnerCredentials;

use super::legacy_estate::make_legacy_estate;
use super::support::NOW;

#[test]
// slow: two 25,000-entry inventory lists span enough SQLite pages to expose compaction performed after rather than before VACUUM.
fn reclaim_compacts_large_inventory_before_vacuum() {
    let mut est = make_legacy_estate(&["inventory compaction fixture"], false, false);
    est.coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("migration");

    // Keep both 25,000-entry populations whose compacted counts are checked
    // below. Short identifiers still span many SQLite pages, so trimming the
    // inventory after VACUUM would leave observable freelist pages.
    let store = SharedContentMigrationStore::new(Arc::clone(&est.storage));
    let mut record = store.load().expect("load record").expect("record");
    record.legacy_chunk_ids = (0..25_000)
        .map(|index| format!("chunk-{index:08}"))
        .collect();
    record.legacy_vector_keys = (0..25_000)
        .map(|index| format!("vector-{index:08}"))
        .collect();
    store.save(&record, NOW).expect("save inflated record");

    let report = est
        .coord
        .complete_shared_content_reclaim(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("reclaim")
        .expect("maintenance report");
    assert_eq!(report.freelist_pages_after, 0);

    let completed = store.load().expect("load completed").expect("record");
    assert_eq!(completed.legacy_chunk_count, Some(25_000));
    assert_eq!(completed.legacy_vector_key_count, Some(25_000));
    assert!(completed.legacy_chunk_ids.is_empty());
    assert!(completed.legacy_vector_keys.is_empty());

    // The post-maintenance completion save must not recreate the removed
    // inventory as freelist. This assertion failed on the pinned RC even
    // though MaintenanceReport itself claimed freelist_pages_after == 0.
    let connection =
        persistence_kit::encryption::sqlite_open_v2(&est.path, rusqlite::OpenFlags::default())
            .expect("SQLite initialisation refused")
            .expect("open probe");
    let actual_freelist: i64 = connection
        .query_row("PRAGMA freelist_count", [], |row| row.get(0))
        .expect("freelist probe");
    assert_eq!(actual_freelist, 0);
}

/// Simulated interrupted upgrade: migration ran through P4 (ReclaimPending)
/// in a prior invocation but the process was killed before the reclaim step
/// completed — or the binary predated `run_shared_content_reclaim_if_pending`.
/// A fresh `EstateCoordinator` (the next `mootx01 upgrade` run) must complete
/// the reclaim from the stranded state without any additional migration steps.
/// Rust twin of Swift `preStrandedEstateCompletesOnReclaim`.
#[test]
fn pre_stranded_estate_completes_on_reclaim() {
    // Build a legacy estate, run P1–P4 migration, then drop the coordinator
    // without calling reclaim — simulating an interrupted upgrade.
    let (path, _scratch) = {
        let mut est = make_legacy_estate(&["stranded content for reclaim"], false, false);
        let report = est
            .coord
            .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
            .expect("migration to reclaimPending");
        assert_eq!(
            report.state,
            SharedContentMigrationState::ReclaimPending,
            "estate must reach ReclaimPending before the simulated interruption"
        );
        // Dropping est here: its scratch directory moves out, so the SQLite
        // file stays on disk while the coordinator releases its connection,
        // simulating a process exit mid-upgrade.
        (est.path.clone(), est.scratch)
    };

    // Reopen with a fresh coordinator — the next `mootx01 upgrade` invocation.
    let mut fresh_coord = EstateCoordinator::new();
    let sqlite_store =
        SqliteDrawerStore::from_path(path.to_string_lossy().as_ref(), NOW, None, 5.0)
            .expect("SqliteDrawerStore::from_path");
    let store: Arc<dyn DrawerStore> = Arc::new(sqlite_store);
    let fresh_handle = fresh_coord
        .open(store, OwnerCredentials::new("scm-owner"), 0, 100)
        .expect("reopen");

    // The reclaim must succeed and report physical maintenance.
    let maintenance = fresh_coord
        .complete_shared_content_reclaim(&fresh_handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("complete_shared_content_reclaim")
        .expect("maintenance report: SQLite estate must return Some");
    assert!(
        maintenance.performed,
        "SQLite reclaim must report performed=true"
    );
    assert_eq!(maintenance.backend, "sqlite");

    // State machine must land at Complete.
    assert_eq!(
        fresh_coord.shared_content_migration_state(&fresh_handle),
        Some(SharedContentMigrationState::Complete),
        "estate must be Complete after reclaim on a stranded ReclaimPending estate"
    );
}

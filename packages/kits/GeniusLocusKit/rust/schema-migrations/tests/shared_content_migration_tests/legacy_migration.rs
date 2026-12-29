// codechi:test rit
//! A legacy estate migrates selectively, verifies and reclaims, on the storage's shared VectorStore.
//! Past 150 lines: `legacy_estate_migrates_selectively_and_verifies` is one 100-line test, moved
//! whole.

use std::sync::Arc;

use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusIndexUnitPolicy, CorpusOperatingMode,
    EmbeddingModelConfig,
};
use corpus_kit_providers::default_ensemble;
use genius_locus_kit::intake::LocusDrawerContentSource;
use genius_locus_kit_migrations::{SharedContentMigrationError, SharedContentMigrationExt, SharedContentMigrationState};

use super::legacy_estate::make_legacy_estate;
use super::support::{protected_payload, NOW};

#[test]
// slow: the three-source SQLite fixture is rebuilt and verified, then checkpointed and vacuumed before recall is checked again.
fn legacy_estate_migrates_selectively_and_verifies() {
    let contents = [
        "The migration must keep this drawer intact.",
        "A second drawer with distinct content for recall.",
        "Third drawer about physical page reclamation.",
    ];
    let mut est = make_legacy_estate(&contents, false, true);
    let protected_before =
        protected_payload(&est.storage, &est.drawer_ids[0]).expect("protected row");

    let report = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("migration");
    assert_eq!(report.state, SharedContentMigrationState::ReclaimPending);
    assert_eq!(report.legacy_chunk_count, 3);
    assert_eq!(report.legacy_vector_key_count, 3);
    assert_eq!(report.rebuilt_content_count, 3);

    assert!(est.storage.row_store().count("chunks", None).is_err());
    assert!(est
        .storage
        .row_store()
        .count("corpus_metadata", None)
        .is_err());

    // Drawer-keyed rows exist; protected row survived byte-identically.
    assert_eq!(
        protected_payload(&est.storage, &est.drawer_ids[0]),
        Some(protected_before)
    );

    // Rebuilt lane hydrates directly: BM25 hits ARE drawer IDs.
    let estate = est.coord.estate_for(&est.handle).unwrap().clone();
    let engine = CorpusContentEngine::open(
        Arc::clone(&est.storage),
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Attached,
            CorpusIndexUnitPolicy::WholeContent,
        )
        .unwrap(),
        Arc::new(LocusDrawerContentSource::new(estate)),
        vec![EmbeddingModelConfig::Deterministic],
    )
    .expect("engine");
    let hits = engine.bm25_top_k("page reclamation", 5).expect("bm25");
    assert_eq!(
        hits.first().map(|(id, _)| id.as_str()),
        Some(est.drawer_ids[2].as_str())
    );

    // Idempotent re-run, then reclaim completion.
    let rerun = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("re-run");
    assert_eq!(rerun.state, SharedContentMigrationState::ReclaimPending);
    let status_before = est.coord.shared_content_reclaim_status(&est.handle);
    assert_eq!(
        status_before.state,
        Some(SharedContentMigrationState::ReclaimPending)
    );
    // Reclaim completion runs the PHYSICAL reclamation (WAL checkpoint +
    // VACUUM): the retired legacy tables' pages must actually leave the
    // filesystem, and the status surface must report the outcome.
    let maintenance = est
        .coord
        .complete_shared_content_reclaim(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("reclaim complete")
        .expect("maintenance report");
    assert!(maintenance.performed);
    assert_eq!(maintenance.backend, "sqlite");
    assert_eq!(maintenance.freelist_pages_after, 0);
    assert!(maintenance.reclaimed_bytes > 0);
    assert!(
        maintenance.file_size_bytes_after + maintenance.wal_bytes_after
            < maintenance.file_size_bytes_before + maintenance.wal_bytes_before
    );
    assert_eq!(
        est.coord.shared_content_migration_state(&est.handle),
        Some(SharedContentMigrationState::Complete)
    );
    let status_after = est.coord.shared_content_reclaim_status(&est.handle);
    assert_eq!(
        status_after.state,
        Some(SharedContentMigrationState::Complete)
    );
    assert_eq!(
        status_after.reclaimed_bytes,
        Some(maintenance.reclaimed_bytes)
    );

    // Recall still works over the vacuumed file: the reclamation freed
    // pages, never derived state.
    let post_hits = engine.bm25_top_k("page reclamation", 5).expect("bm25");
    assert_eq!(
        post_hits.first().map(|(id, _)| id.as_str()),
        Some(est.drawer_ids[2].as_str())
    );
}

/// The `LegacyDerivedCleared` deletes run on the estate storage's shared
/// VectorStore (SYNAPSEKIT_SPEC § 11). A live store on that storage opened
/// with a different sidecar makes the lookup refuse, so the step stops before
/// deleting anything; a store constructed directly would not see the held one
/// and the migration would run through. With the matching sidecar the held
/// store is the store the migration used: the lookup afterwards returns the
/// same `Arc`. Twin of Swift `legacyDerivedClearedUsesTheStoragesSharedVectorStore`.
#[test]
// slow: SQLite migration first refuses a conflicting sidecar, then rebuilds while the matching shared vector store remains held.
fn legacy_derived_cleared_uses_the_storages_shared_vector_store() {
    use synapsekit::VectorStore;
    let mut est = make_legacy_estate(&["Shared store drawer one.", "Shared store drawer two."], false, true);
    let vectors_before = est.storage.row_store().count("vectors", None).expect("count vectors");

    {
        let _mismatched =
            VectorStore::shared_for(Arc::clone(&est.storage), Some(est.scratch.join("other.vec")))
                .expect("hold a store with another sidecar");
        match est.coord.run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble()) {
            Err(SharedContentMigrationError::StorageFailure { state, reason }) => {
                assert_eq!(state, SharedContentMigrationState::LegacyInventoryCaptured);
                assert!(reason.contains("shared VectorStore lookup"), "reason: {reason}");
            }
            other => panic!(
                "the migration must refuse a storage whose live store has another sidecar, got {other:?}"
            ),
        }
        assert_eq!(
            est.storage.row_store().count("vectors", None).expect("count vectors"),
            vectors_before,
            "the refused lookup deleted nothing"
        );
    }

    let sidecar = VectorStore::default_sidecar_path(&est.storage);
    let held = VectorStore::shared_for(Arc::clone(&est.storage), sidecar.clone()).expect("hold the store");
    let report = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("migration");
    assert_eq!(report.state, SharedContentMigrationState::ReclaimPending);
    let after = VectorStore::shared_for(Arc::clone(&est.storage), sidecar).expect("lookup after the migration");
    assert!(Arc::ptr_eq(&held, &after), "one storage, one store: the lookup returns the held instance");
}

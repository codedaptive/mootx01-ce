// codechi:test rit
//! A fresh estate bypasses the legacy lane, and the 1.0 -> 1.1 hop's estate format stamp.
//! Past 150 lines: its six tests are the one estate format stamp rule (fresh branch and 1.0 -> 1.1
//! hop), kept together.

use std::collections::BTreeMap;
use std::sync::Arc;

use corpus_kit::{CorpusContentEngine, CorpusOperatingMode, EmbeddingModelConfig};
use corpus_kit_providers::default_ensemble;
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{
    SharedContentMigrationExt, SharedContentMigrationRecord, SharedContentMigrationState,
    SharedContentMigrationStore,
};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;

use super::legacy_estate::make_legacy_estate;
use super::support::{open_fresh_estate, stamp_format, stored_format, NOW};

#[test]
fn fresh_estate_bypasses_and_never_creates_legacy_tables() {
    let mut coord = EstateCoordinator::new();
    let backing = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&backing), NOW, None).unwrap());
    let handle = coord
        .open(store, OwnerCredentials::new("scm-fresh"), 0, 100)
        .expect("open");
    let report = coord
        .run_shared_content_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("fresh migration");
    assert_eq!(report.state, SharedContentMigrationState::Complete);
    assert_eq!(report.legacy_chunk_count, 0);
    let storage: Arc<dyn Storage> = backing;
    for declaration in corpus_kit::attached_component_declarations()
        .into_iter()
        .chain([corpus_kit::attached_declaration()])
    {
        storage.migrate(&declaration).expect("install current attached schema");
    }
    assert!(!EstateCoordinator::shared_content_lane_must_stay_dark(
        &storage, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), None
    ).unwrap());
    let reopened = coord
        .run_shared_content_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("current-format reopen");
    assert_eq!(reopened.state, SharedContentMigrationState::Complete);
    assert!(storage.row_store().count("chunks", None).is_err());
}

// The estate format stamp belongs to the chain hop whose target it is. The
// shared-content step is the 1.0 -> 1.1 hop: it writes V1_1 only over a stored
// stamp below V1_1, never over an absent stamp and never over a higher one.

#[test]
fn fresh_branch_leaves_a_stamp_above_the_hop_target_untouched() {
    let (mut coord, handle, storage) = open_fresh_estate("scm-stamp-fresh");
    stamp_format(&storage, EstateFormatVersion::V1_18);
    coord
        .run_shared_content_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("fresh migration");
    assert_eq!(stored_format(&storage), Some(EstateFormatVersion::V1_18));
}

#[test]
fn complete_record_with_matching_fingerprint_leaves_a_higher_stamp_untouched() {
    let (mut coord, handle, storage) = open_fresh_estate("scm-stamp-complete");
    let models = || vec![EmbeddingModelConfig::Deterministic];
    storage
        .migrate(&SharedContentMigrationStore::schema_declaration())
        .expect("record schema");
    SharedContentMigrationStore::new(Arc::clone(&storage))
        .save(
            &SharedContentMigrationRecord {
                state: SharedContentMigrationState::Complete,
                detected_layout: "current".to_string(),
                legacy_chunk_ids: vec![],
                legacy_vector_keys: vec![],
                protected_baseline: BTreeMap::new(),
                rebuild_cursor: None,
                rebuilt_content_count: 0,
                estimated_reclaimable_bytes: None,
                reclaimed_bytes: None,
                legacy_chunk_count: None,
                legacy_vector_key_count: None,
                ensemble_fingerprint: Some(CorpusContentEngine::configuration_fingerprint_for(
                    CorpusOperatingMode::Attached,
                    &models(),
                )),
                provider_generations: None,
                circuit_breaker: None,
            },
            NOW,
        )
        .expect("seed complete record");
    stamp_format(&storage, EstateFormatVersion::V1_18);
    let report = coord
        .run_shared_content_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, models())
        .expect("complete-record run");
    assert_eq!(report.state, SharedContentMigrationState::Complete);
    assert_eq!(stored_format(&storage), Some(EstateFormatVersion::V1_18));
}

#[test]
// slow: a SQLite estate is migrated, reclaimed and rebuilt with an added RI provider before its higher stamp is checked.
fn ensemble_upgrade_end_of_rebuild_leaves_a_higher_stamp_untouched() {
    let mut est = make_legacy_estate(&["Stamp fixture drawer about estates."], false, false);
    est.coord
        .run_shared_content_migration(
            &est.handle,
            Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()),
            NOW,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("first migration");
    est.coord
        .complete_shared_content_reclaim(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("reclaim");
    stamp_format(&est.storage, EstateFormatVersion::V1_18);
    let upgraded = est
        .coord
        .run_shared_content_migration(
            &est.handle,
            Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()),
            NOW,
            vec![
                EmbeddingModelConfig::Deterministic,
                EmbeddingModelConfig::RandomIndexing {
                    provider: Box::new(corpus_kit_providers::RandomIndexingProvider::new()),
                },
            ],
        )
        .expect("upgrade");
    assert_eq!(upgraded.state, SharedContentMigrationState::ReclaimPending);
    assert_eq!(stored_format(&est.storage), Some(EstateFormatVersion::V1_18));
}

#[test]
// slow: make_legacy_estate captures source text through write_ssc_facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn hop_from_1_0_stamps_1_1_on_legacy_and_on_fresh_estates() {
    let mut est = make_legacy_estate(&["Stamp hop fixture drawer."], false, false);
    stamp_format(&est.storage, EstateFormatVersion::V1_0);
    est.coord
        .run_shared_content_migration(
            &est.handle,
            Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()),
            NOW,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("legacy hop");
    assert_eq!(stored_format(&est.storage), Some(EstateFormatVersion::V1_1));

    let (mut coord, handle, storage) = open_fresh_estate("scm-stamp-hop");
    stamp_format(&storage, EstateFormatVersion::V1_0);
    coord
        .run_shared_content_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("fresh hop");
    assert_eq!(stored_format(&storage), Some(EstateFormatVersion::V1_1));
}

#[test]
fn unstamped_estates_stay_unstamped() {
    let (mut coord, handle, storage) = open_fresh_estate("scm-stamp-none");
    assert_eq!(stored_format(&storage), None);
    coord
        .run_shared_content_migration(&handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, default_ensemble())
        .expect("fresh migration");
    assert_eq!(stored_format(&storage), None);

    let mut est = make_legacy_estate(&["Unstamped legacy fixture drawer."], false, false);
    assert_eq!(stored_format(&est.storage), None);
    est.coord
        .run_shared_content_migration(
            &est.handle,
            Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()),
            NOW,
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("legacy migration");
    assert_eq!(stored_format(&est.storage), None);
}

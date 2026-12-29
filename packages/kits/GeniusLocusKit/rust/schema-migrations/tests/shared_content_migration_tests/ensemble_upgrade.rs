// codechi:test rit
//! A larger ensemble darkens the lane until the upgrade covers the added provider.

use std::sync::Arc;

use corpus_kit::{CorpusContentConfiguration, CorpusContentEngine, CorpusIndexUnitPolicy, CorpusOperatingMode};
use genius_locus_kit::intake::LocusDrawerContentSource;
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::{SharedContentMigrationExt, SharedContentMigrationState};

use super::legacy_estate::make_legacy_estate;
use super::support::NOW;

#[test]
// slow: two SQLite migrations and reclaims compare one-provider coverage with a newly trained RI provider.
fn ensemble_upgrade_covers_added_provider_and_stays_dark_until_then() {
    let mut est = make_legacy_estate(
        &[
            "Upgrade fixture drawer one about estates.",
            "Upgrade fixture drawer two about coverage.",
        ],
        false,
        true,
    );

    // Migrate under a ONE-provider configuration and finish reclaim.
    let small = vec![corpus_kit::corpus::EmbeddingModelConfig::Deterministic];
    let small_fp =
        CorpusContentEngine::configuration_fingerprint_for(CorpusOperatingMode::Attached, &small);
    let first = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, small)
        .expect("first migration");
    assert_eq!(first.state, SharedContentMigrationState::ReclaimPending);
    est.coord
        .complete_shared_content_reclaim(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("reclaim");
    assert!(!EstateCoordinator::shared_content_lane_must_stay_dark(
        &est.storage,
        Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()),
        Some(small_fp.as_str())
    ).unwrap());

    // Wire a LARGER ensemble: the completed record is NOT trusted — the
    // lane goes dark and the estate enters a follow-on upgrade.
    let big = || {
        vec![
            corpus_kit::corpus::EmbeddingModelConfig::Deterministic,
            corpus_kit::corpus::EmbeddingModelConfig::RandomIndexing {
                provider: Box::new(corpus_kit_providers::RandomIndexingProvider::new()),
            },
        ]
    };
    let big_fp =
        CorpusContentEngine::configuration_fingerprint_for(CorpusOperatingMode::Attached, &big());
    assert!(EstateCoordinator::shared_content_lane_must_stay_dark(
        &est.storage,
        Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()),
        Some(big_fp.as_str())
    ).unwrap());

    // The upgrade trains the ADDED provider, backfills ONLY its missing
    // coverage, re-verifies, and restamps the fingerprint.
    let upgraded = est
        .coord
        .run_shared_content_migration(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW, big())
        .expect("upgrade");
    assert_eq!(upgraded.state, SharedContentMigrationState::ReclaimPending);
    est.coord
        .complete_shared_content_reclaim(&est.handle, Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()), NOW)
        .expect("reclaim 2");
    assert!(!EstateCoordinator::shared_content_lane_must_stay_dark(
        &est.storage,
        Some(&persistence_kit_schema_migrations::mint_schema_upgrade_admission()),
        Some(big_fp.as_str())
    ).unwrap());

    // Every provider covers every drawer, and BM25 still serves.
    let estate = est.coord.estate_for(&est.handle).unwrap().clone();
    let engine = CorpusContentEngine::open(
        Arc::clone(&est.storage),
        CorpusContentConfiguration::new(
            CorpusOperatingMode::Attached,
            CorpusIndexUnitPolicy::WholeContent,
        )
        .unwrap(),
        Arc::new(LocusDrawerContentSource::new(estate)),
        big(),
    )
    .expect("engine");
    assert_eq!(
        engine
            .covered_count("corpus-deterministic-v1")
            .expect("count"),
        Some(est.drawer_ids.len())
    );
    assert_eq!(
        engine.covered_count("random-indexing-v1").expect("count"),
        Some(est.drawer_ids.len())
    );
    let hits = engine.bm25_top_k("coverage", 5).expect("bm25");
    assert_eq!(
        hits.first().map(|(id, _)| id.as_str()),
        Some(est.drawer_ids[1].as_str())
    );
}

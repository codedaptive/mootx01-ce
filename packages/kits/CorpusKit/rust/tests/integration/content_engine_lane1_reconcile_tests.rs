//! Lane-1 claim reconcile coverage (SPEC I-21): a released lane-1 claim stays
//! released, and a provider new to the estate claims both lanes.

use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusContentSource, CorpusContentStore,
    CorpusDocumentStore, CorpusIndexUnitPolicy, CorpusOperatingMode, EmbeddingModelConfig,
};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use std::sync::Arc;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

fn in_memory_storage() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    Arc::new(InMemoryStorage::new(config))
}

fn make_standalone(
    index_unit: CorpusIndexUnitPolicy,
) -> (
    CorpusContentEngine,
    Arc<CorpusDocumentStore>,
    Arc<dyn Storage>,
) {
    let storage = in_memory_storage();
    let config =
        CorpusContentConfiguration::new(CorpusOperatingMode::Standalone, index_unit).unwrap();
    #[cfg(feature = "standalone-passages")]
    let passages = matches!(index_unit, CorpusIndexUnitPolicy::TokenWindows { .. });
    #[cfg(not(feature = "standalone-passages"))]
    let passages = false;
    crate::schema_store::migrate_standalone_profile(storage.as_ref(), passages);
    let store = Arc::new(CorpusDocumentStore::new(Arc::clone(&storage)));
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        Arc::clone(&store) as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::Deterministic],
    )
    .expect("open engine");
    (engine, store, storage)
}

fn populated_with_released_lane1() -> (
    CorpusContentEngine,
    Arc<CorpusDocumentStore>,
    Arc<dyn Storage>,
) {
    let (engine, store, storage) = make_standalone(CorpusIndexUnitPolicy::WholeContent);
    store.put("alpha provider coverage", "drawer-a", NOW).unwrap();
    store.put("beta provider coverage", "drawer-b", NOW).unwrap();
    engine.index_content("drawer-a", NOW).unwrap();
    engine.index_content("drawer-b", NOW).unwrap();
    assert_eq!(engine.covered_count("corpus-deterministic-v1").unwrap(), Some(2));

    let claims = synapsekit::VectorRepresentationClaims::new(Arc::clone(&storage));
    let lane1 = synapsekit::VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 1);
    assert!(claims.claims(corpus_kit::CLAIMS_CONSUMER).unwrap().contains(&lane1));
    claims.release_claim(corpus_kit::CLAIMS_CONSUMER, &lane1).unwrap();
    (engine, store, storage)
}

#[test]
fn reconcile_keeps_a_released_lane1_claim_released() {
    let (engine, _store, storage) = populated_with_released_lane1();
    engine.reconcile_configured_providers(NOW).unwrap();

    let claims = synapsekit::VectorRepresentationClaims::new(storage);
    assert_eq!(
        claims.claims(corpus_kit::CLAIMS_CONSUMER).unwrap(),
        vec![synapsekit::VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 0)],
    );
}

#[test]
fn reconcile_claims_lane1_for_an_added_provider_only() {
    let (_engine, store, storage) = populated_with_released_lane1();
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::WholeContent,
    ).unwrap();
    let engine = CorpusContentEngine::open(
        Arc::clone(&storage),
        config,
        store as Arc<dyn CorpusContentSource>,
        vec![
            EmbeddingModelConfig::Deterministic,
            EmbeddingModelConfig::RandomIndexing {
                provider: Box::new(corpus_kit_providers::RandomIndexingProvider::new()),
            },
        ],
    ).unwrap();
    engine.reconcile_configured_providers(NOW).unwrap();
    engine.reindex_with_budget(NOW, &corpus_kit::RetrainingBudget::unbounded()).unwrap();
    assert_eq!(engine.covered_count("random-indexing-v1").unwrap(), Some(2));

    let claims = synapsekit::VectorRepresentationClaims::new(storage);
    let claimed = claims.claims(corpus_kit::CLAIMS_CONSUMER).unwrap();
    assert!(claimed.contains(&synapsekit::VectorRepresentationKey::new("random-indexing-v1", "1.1.0", 0)));
    assert!(claimed.contains(&synapsekit::VectorRepresentationKey::new("random-indexing-v1", "1.1.0", 1)));
    assert!(!claimed.contains(&synapsekit::VectorRepresentationKey::new("corpus-deterministic-v1", "1.0.0", 1)));
}

use corpus_kit::{CorpusContentEngine, CorpusContentStore, CorpusDocumentStore, EmbeddingModelConfig};
use corpus_kit::provider_configuration_store::CorpusProviderConfigurationStore;
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use std::sync::Arc;

#[test]
fn open_leaves_retrain_owed() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let now = 1_700_000_000_000;
    CorpusContentEngine::standalone_on(storage.clone(), vec![EmbeddingModelConfig::Deterministic]).unwrap();
    CorpusDocumentStore::new(storage.clone()).put("harbour ferry lantern", "a", now).unwrap();

    let engine = CorpusContentEngine::standalone_on(
        storage.clone(),
        vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }],
    ).unwrap();
    engine.reconcile_configured_providers(now).unwrap();

    for table in ["corpus_provider_basis", "corpus_provider_coverage", "corpus_provider_configuration"] {
        assert_eq!(storage.row_store().count(table, None).unwrap(), 0, "{table}");
    }
    assert!(engine.basis_retrain_owed().unwrap());
}

#[test]
fn run_provider_train_duty() {
    for scenario in ["train", "empty", "reopen"] {
        let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
        let now = 1_700_000_000_000;
        let open = || CorpusContentEngine::standalone_on(
            storage.clone(),
            vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }],
        ).unwrap();
        let engine = open();
        CorpusDocumentStore::new(storage.clone()).put("harbour ferry lantern", "a", now).unwrap();
        engine.index_content_structural("a", now).unwrap();
        let configuration = CorpusProviderConfigurationStore::new(storage.clone());
        assert_eq!(configuration.generation_token().unwrap(), None, "{scenario}");
        engine.reconcile_configured_providers(now).unwrap();
        assert!(engine.run_provider_train_duty(now).unwrap(), "{scenario}");
        match scenario {
            "train" => {
                assert!(!engine.basis_retrain_owed().unwrap());
                assert_eq!(engine.covered_count("random-indexing-v1").unwrap(), Some(1));
                assert!(configuration.generation_token().unwrap().is_some());
            }
            "empty" => assert!(!engine.run_provider_train_duty(now).unwrap()),
            _ => {
                let reopened = open();
                reopened.reconcile_configured_providers(now).unwrap();
                assert!(!reopened.run_provider_train_duty(now).unwrap());
            }
        }
    }
}

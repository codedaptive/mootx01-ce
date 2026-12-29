use corpus_kit::{CorpusContentEngine, CorpusContentStore, CorpusDocumentStore, EmbeddingModelConfig};
use corpus_kit::provider_configuration_store::CorpusProviderConfigurationStore;
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::{SqliteStorage, Storage};
use queuekit::{persistencekit::PersistenceKitBackend, ObservationStatus, QueueKit, StreamId};
use std::sync::Arc;
use crate::scratch::ScratchDir;
use crate::shared_rows_retained_index::open_sqlite;

#[test]
fn changed_configuration_open_queues_one_training_job() {
    let scratch = ScratchDir::new("open-retrain-owed");
    let storage = open_sqlite(&scratch.file("estate.sqlite3"));
    let queue_storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(
        storage.configuration().queue_sibling("queue.sqlite").unwrap(),
    ).unwrap());
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).unwrap();
    let queue = QueueKit::new(PersistenceKitBackend::new(queue_storage));
    let stream = StreamId("corpus-provider-train".into());
    let now = 1_700_000_000_000;
    drop(CorpusContentEngine::standalone_on(storage.clone(), vec![EmbeddingModelConfig::Deterministic]).unwrap());
    CorpusDocumentStore::new(storage.clone()).put("harbour ferry lantern", "a", now).unwrap();
    for (job, _) in queue.drain_for_stream(&stream, 100, 1_700_000_000.0).unwrap() {
        queue.reply(&job.id, ObservationStatus::Done, vec![]).unwrap();
    }
    CorpusProviderConfigurationStore::new(storage.clone()).mark_current("earlier-generation", now).unwrap();

    for pass in 1..=2 {
        let engine = CorpusContentEngine::standalone_on(
            storage.clone(),
            vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }],
        ).unwrap();
        engine.reconcile_configured_providers(now).unwrap();
        let jobs = queue.live_jobs(&stream).unwrap();
        assert_eq!(jobs.len(), 1, "open pass {pass}");
        assert!(jobs[0].id.0.starts_with("provider-train:"));
        assert!(engine.basis_retrain_owed().unwrap());
        assert_eq!(CorpusProviderConfigurationStore::new(storage.clone()).generation_token().unwrap(),
            Some("earlier-generation".to_string()));
        assert_eq!(storage.row_store().count("corpus_provider_basis", None).unwrap(), 0);
        assert_eq!(storage.row_store().count("corpus_provider_coverage", None).unwrap(), 0);
    }
}

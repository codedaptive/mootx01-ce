use corpus_kit::{CorpusContentEngine, CorpusContentStore, CorpusDocumentStore, EmbeddingModelConfig};
use corpus_kit::provider_configuration_store::CorpusProviderConfigurationStore;
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::{BackendConfiguration, SqliteStorage, Storage};
use queuekit::{persistencekit::PersistenceKitBackend, ObservationStatus, QueueKit, StreamId};
use std::collections::HashSet;
use std::sync::Arc;
use crate::setup::provider_train_owed::{cases, Row};
use crate::scratch::ScratchDir;
use crate::shared_rows_retained_index::open_sqlite;

cases! {
    pending => Row::Pending,
    claimed => Row::Claimed,
    done => Row::Done,
    none => Row::None,
    any_fingerprint => Row::AnyFingerprint,
    queue_open_failure => Row::QueueOpenFailure,
    queue_read_failure => Row::QueueReadFailure,
}

fn provider_train_owed(row: Row) {
    let scratch = ScratchDir::new("provider-train-owed");
    let storage = open_sqlite(&scratch.file("estate.sqlite3"));
    let now = 1_700_000_000_000;
    if row != Row::None {
        drop(CorpusContentEngine::standalone_on(storage.clone(), vec![EmbeddingModelConfig::Deterministic]).unwrap());
        CorpusDocumentStore::new(storage.clone()).put("harbour ferry lantern", "a", now).unwrap();
        CorpusProviderConfigurationStore::new(storage.clone()).mark_current("earlier-generation", now).unwrap();
    }
    let engine = CorpusContentEngine::standalone_on(
        storage.clone(),
        vec![EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }],
    ).unwrap();
    let queue_config = storage.configuration().queue_sibling("queue.sqlite").unwrap();
    if row == Row::QueueOpenFailure {
        let BackendConfiguration::Sqlite { ref path, .. } = queue_config.backend else {
            panic!("expected a SQLite queue sibling");
        };
        assert!(!std::path::Path::new(path).exists());
        std::fs::write(path, b"not a sqlite database").unwrap();
        assert!(engine.provider_train_owed().is_err());
        return;
    }
    if matches!(row, Row::Pending | Row::Claimed | Row::Done | Row::AnyFingerprint) {
        engine.reconcile_configured_providers(now).unwrap();
    }
    let queue_storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(queue_config.clone()).unwrap());
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).unwrap();
    if row == Row::QueueReadFailure {
        let BackendConfiguration::Sqlite { ref path, .. } = queue_config.backend else {
            panic!("expected a SQLite queue sibling");
        };
        crate::raw_connection::raw(path).execute_batch(
            "ALTER TABLE queuekit_jobs RENAME TO hidden_queuekit_jobs",
        ).unwrap();
        assert!(engine.provider_train_owed().is_err());
        return;
    }
    let queue = QueueKit::new(PersistenceKitBackend::new(queue_storage));
    let stream = StreamId("corpus-provider-train".into());
    let mut completed_id = None;
    if matches!(row, Row::Claimed | Row::Done) {
        let claimed = queue.drain_for_stream(&stream, 1, 1_700_000_000.0).unwrap();
        assert_eq!(claimed.len(), 1);
        if row == Row::Done {
            let id = claimed[0].0.id.clone();
            queue.reply(&id, ObservationStatus::Done, Vec::new()).unwrap();
            completed_id = Some(id);
        }
    }
    let before: HashSet<_> = queue.live_jobs(&stream).unwrap().into_iter().map(|job| job.id).collect();
    match row {
        Row::Pending | Row::Claimed | Row::AnyFingerprint => {
            assert_eq!(before.len(), 1);
            if row == Row::AnyFingerprint {
                let other = CorpusContentEngine::standalone_on(
                    storage.clone(), vec![EmbeddingModelConfig::Deterministic],
                ).unwrap();
                assert_eq!(other.provider_train_owed().unwrap(), true);
            } else {
                assert_eq!(engine.provider_train_owed().unwrap(), true);
            }
            let after: HashSet<_> = queue.live_jobs(&stream).unwrap().into_iter().map(|job| job.id).collect();
            assert_eq!(after, before);
            if row == Row::Pending {
                assert_eq!(queue.drain_for_stream(&stream, 1, 1_700_000_000.0).unwrap().len(), 1);
            } else if row == Row::Claimed {
                let claimed: HashSet<_> = queue.in_flight().unwrap().into_iter().map(|job| job.id).collect();
                assert_eq!(claimed, before);
            }
        }
        Row::Done => {
            assert!(before.is_empty());
            assert_eq!(engine.provider_train_owed().unwrap(), false);
            let completed: Vec<_> = queue.completed(Some(&stream)).unwrap().into_iter().map(|job| job.id).collect();
            assert_eq!(completed, vec![completed_id.unwrap()]);
        }
        Row::None => {
            assert!(before.is_empty());
            assert_eq!(engine.provider_train_owed().unwrap(), false);
        }
        Row::QueueOpenFailure | Row::QueueReadFailure => unreachable!(),
    }
}

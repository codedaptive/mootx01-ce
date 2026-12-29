use std::sync::Arc;
use corpus_kit::{Corpus, CorpusContentEngine, EmbeddingModelConfig};
use persistence_kit::Storage;
use crate::migrate_recording_storage::MigrateRecordingStorage;
use crate::scratch::ScratchDir;
use crate::sqlite_storage::sqlite;

#[test]
fn corpus_open_many_current_does_not_migrate() {
    let scratch = ScratchDir::new("corpus-current-open");
    let path = scratch.file("estate.sqlite3");
    drop(Corpus::open_many(sqlite(&path), vec![EmbeddingModelConfig::Deterministic]).unwrap());
    let recording = Arc::new(MigrateRecordingStorage::new(sqlite(&path)));
    let storage: Arc<dyn Storage> = recording.clone();
    let _corpus = Corpus::open_many(storage, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    assert_eq!(*recording.migrations.lock().unwrap(), Vec::<String>::new());
    let existing = recording.existing.lock().unwrap();
    for kit in ["CorpusKit", "CorpusKitBasis", "CorpusKitCounts", "CorpusKitErasures",
        "CorpusKitRemovedSources", "CorpusKitSyncEngineState", "InvertedIndexStore", "SynapseKit"] {
        assert!(existing.iter().any(|id| id == kit), "missing {kit}: {existing:?}");
    }
}

#[test]
fn standalone_on_current_does_not_migrate() {
    let scratch = ScratchDir::new("standalone-current-open");
    let path = scratch.file("estate.sqlite3");
    drop(CorpusContentEngine::standalone_on(sqlite(&path), vec![EmbeddingModelConfig::Deterministic]).unwrap());
    let recording = Arc::new(MigrateRecordingStorage::new(sqlite(&path)));
    let storage: Arc<dyn Storage> = recording.clone();
    let _engine = CorpusContentEngine::standalone_on(storage, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    assert_eq!(*recording.migrations.lock().unwrap(), Vec::<String>::new());
    let mut existing = recording.existing.lock().unwrap().clone();
    existing.sort();
    #[cfg(not(feature = "standalone-passages"))]
    let expected = ["CorpusKitBasis", "CorpusKitCounts", "CorpusKitDocuments", "CorpusKitIndexState",
        "CorpusKitProviderConfiguration", "CorpusKitProviderCoverage", "CorpusKitStandalone",
        "CorpusKitSyncEngineState", "InvertedIndexStore", "SynapseKit", "SynapseKitClaims"];
    #[cfg(feature = "standalone-passages")]
    let expected = ["CorpusKitBasis", "CorpusKitCounts", "CorpusKitDocuments", "CorpusKitIndexConfiguration",
        "CorpusKitIndexState", "CorpusKitProviderConfiguration", "CorpusKitProviderCoverage", "CorpusKitStandalone",
        "CorpusKitSyncEngineState", "InvertedIndexStore", "SynapseKit", "SynapseKitClaims"];
    assert_eq!(existing, expected);
}

#[test]
fn corpus_open_many_fresh_records_migration() {
    let scratch = ScratchDir::new("corpus-fresh-open");
    let recording = Arc::new(MigrateRecordingStorage::new(sqlite(&scratch.file("estate.sqlite3"))));
    let storage: Arc<dyn Storage> = recording.clone();
    let _corpus = Corpus::open_many(storage, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    assert!(recording.migrations.lock().unwrap().iter().any(|id| id == "CorpusKit"));
}

#[test]
fn standalone_on_fresh_records_migration() {
    let scratch = ScratchDir::new("standalone-fresh-open");
    let recording = Arc::new(MigrateRecordingStorage::new(sqlite(&scratch.file("estate.sqlite3"))));
    let storage: Arc<dyn Storage> = recording.clone();
    let _engine = CorpusContentEngine::standalone_on(storage, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    let migrations = recording.migrations.lock().unwrap();
    for kit in ["CorpusKitDocuments", "CorpusKitIndexState", "CorpusKitBasis", "CorpusKitStandalone"] {
        assert!(migrations.iter().any(|id| id == kit), "missing {kit}: {migrations:?}");
    }
}

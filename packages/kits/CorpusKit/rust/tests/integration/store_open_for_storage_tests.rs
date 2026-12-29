use std::sync::Arc;
use corpus_kit::{CorpusSyncEngineInitializationState, CorpusSyncEngineKind, CorpusSyncEngineStateStore, InvertedIndexStore};
use persistence_kit::Storage;
use crate::migrate_recording_storage::MigrateRecordingStorage;
use crate::scratch::ScratchDir;
use crate::raw_connection::raw;
use crate::sqlite_storage::sqlite;

#[test]
fn inverted_index_open_for_storage_fresh_creates_ledger() {
    let scratch = ScratchDir::new("index-store-fresh");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite(&path);
    let _store = InvertedIndexStore::open_for_storage(&storage).unwrap();
    let version: i64 = raw(&path).query_row(
        "SELECT version FROM _storagekit_migrations WHERE kit_id = ?1", ["InvertedIndexStore"], |row| row.get(0),
    ).unwrap();
    assert_eq!(version, 1);
}

#[test]
fn inverted_index_open_for_storage_current_preserves_data_without_migration() {
    let scratch = ScratchDir::new("index-store-current");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite(&path);
    let store = InvertedIndexStore::open_for_storage(&storage).unwrap();
    store.index("document-1", &["harbour".to_string(), "ferry".to_string()]).unwrap();
    drop(store);
    drop(storage);
    let recording = Arc::new(MigrateRecordingStorage::new(sqlite(&path)));
    let storage: Arc<dyn Storage> = recording.clone();
    let store = InvertedIndexStore::open_for_storage(&storage).unwrap();
    assert_eq!(store.document_count().unwrap(), 1);
    assert_eq!(*recording.migrations.lock().unwrap(), Vec::<String>::new());
}

#[test]
fn sync_engine_state_open_for_storage_fresh_creates_ledger() {
    let scratch = ScratchDir::new("sync-store-fresh");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite(&path);
    let _store = CorpusSyncEngineStateStore::open_for_storage(&storage).unwrap();
    let version: i64 = raw(&path).query_row(
        "SELECT version FROM _storagekit_migrations WHERE kit_id = ?1", ["CorpusKitSyncEngineState"], |row| row.get(0),
    ).unwrap();
    assert_eq!(version, 1);
}

#[test]
fn sync_engine_state_open_for_storage_current_preserves_data_without_migration() {
    let scratch = ScratchDir::new("sync-store-current");
    let path = scratch.file("estate.sqlite3");
    let storage = sqlite(&path);
    let store = CorpusSyncEngineStateStore::open_for_storage(&storage).unwrap();
    raw(&path).execute(
        "INSERT INTO corpus_sync_engine_state (engine_kind, initialization_state) VALUES ('federation', 'initialized')", [],
    ).unwrap();
    drop(store);
    drop(storage);
    let recording = Arc::new(MigrateRecordingStorage::new(sqlite(&path)));
    let storage: Arc<dyn Storage> = recording.clone();
    let store = CorpusSyncEngineStateStore::open_for_storage(&storage).unwrap();
    assert_eq!(store.state(CorpusSyncEngineKind::Federation).unwrap(), Some(CorpusSyncEngineInitializationState::Initialized));
    assert_eq!(*recording.migrations.lock().unwrap(), Vec::<String>::new());
}

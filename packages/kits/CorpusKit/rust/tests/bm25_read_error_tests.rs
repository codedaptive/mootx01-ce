// codechi:test rit
use std::collections::HashSet;
use std::sync::Arc;

use corpus_kit::{
    Algorithm, BM25Parameters, CorpusContentEngine, CorpusKitError, EmbeddingModelConfig,
    InvertedIndexStore,
};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};
use rusqlite::Connection;
use uuid::Uuid;

use crate::scratch::ScratchDir;

fn indexed_engine() -> (CorpusContentEngine, Connection, ScratchDir) {
    let scratch = ScratchDir::new("bm25-read-errors");
    let path = scratch.file("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 1.0 },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).unwrap());
    let engine = CorpusContentEngine::standalone_on(
        storage,
        vec![EmbeddingModelConfig::Deterministic],
    ).unwrap();
    engine.ingest("keyword indexed content", "doc-a", 1_000).unwrap();
    let raw = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("raw SQLite connection")
        .expect("open raw connection");
    (engine, raw, scratch)
}

fn indexed_store() -> (Arc<InvertedIndexStore>, Connection, ScratchDir) {
    let scratch = ScratchDir::new("bm25-store-read-errors");
    let path = scratch.file("estate.sqlite");
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 1.0 },
    );
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).unwrap());
    let store = InvertedIndexStore::open_for_storage(&storage).unwrap();
    store.index("doc-a", &["keyword".to_string()]).unwrap();
    let raw = persistence_kit::sqlite_open_v2(&path, rusqlite::OpenFlags::default())
        .expect("raw SQLite connection")
        .expect("open raw connection");
    (store, raw, scratch)
}

fn hide_termfreqs(raw: &Connection) {
    raw.execute_batch("ALTER TABLE iix_termfreqs RENAME TO hidden_termfreqs").unwrap();
}

#[test]
fn bm25_top_k_surfaces_a_failed_keyword_load() {
    let (engine, raw, _scratch) = indexed_engine();
    hide_termfreqs(&raw);
    let scope = HashSet::from(["doc-a".to_string()]);
    let unscoped = engine.bm25_top_k("keyword", 10);
    let scoped = engine.bm25_top_k_within("keyword", 10, Some(&scope));
    assert!(matches!(unscoped, Err(CorpusKitError::StoreUnavailable(_))));
    assert!(matches!(scoped, Err(CorpusKitError::StoreUnavailable(_))));
}

#[test]
fn recall_surfaces_a_failed_keyword_load() {
    let (engine, raw, _scratch) = indexed_engine();
    hide_termfreqs(&raw);
    assert!(matches!(engine.recall("keyword", 10), Err(CorpusKitError::StoreUnavailable(_))));
}

#[test]
fn bm25_top_k_by_source_surfaces_a_failed_keyword_load() {
    let (engine, raw, _scratch) = indexed_engine();
    hide_termfreqs(&raw);
    let scope = HashSet::from(["doc-a".to_string()]);
    let unscoped = engine.bm25_top_k_by_source("keyword", 10);
    let scoped = engine.bm25_top_k_by_source_within("keyword", 10, &scope);
    assert!(matches!(unscoped, Err(CorpusKitError::StoreUnavailable(_))));
    assert!(matches!(scoped, Err(CorpusKitError::StoreUnavailable(_))));
}

#[test]
fn store_top_k_surfaces_a_failed_load() {
    let (store, raw, _scratch) = indexed_store();
    hide_termfreqs(&raw);
    let terms = ["keyword".to_string()];
    let unscoped = store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand);
    let scoped = store.top_k_within(&terms, 10, BM25Parameters::default(), &|_| true);
    assert!(unscoped.is_err());
    assert!(scoped.is_err());
}

#[test]
fn store_build_index_surfaces_a_failed_load() {
    let (store, raw, _scratch) = indexed_store();
    hide_termfreqs(&raw);
    assert!(store.build_index(BM25Parameters::default()).is_err());
}

#[test]
fn store_document_count_surfaces_a_failed_read() {
    let (store, raw, _scratch) = indexed_store();
    raw.execute_batch("ALTER TABLE iix_doclens RENAME TO hidden_doclens").unwrap();
    assert!(store.document_count().is_err());
}

#[test]
fn a_failed_keyword_load_is_not_cached_as_an_empty_index() {
    let (store, raw, _scratch) = indexed_store();
    hide_termfreqs(&raw);
    let terms = ["keyword".to_string()];
    assert!(store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).is_err());
    raw.execute_batch("ALTER TABLE hidden_termfreqs RENAME TO iix_termfreqs").unwrap();
    let hits = store.top_k(&terms, 10, BM25Parameters::default(), Algorithm::Wand).unwrap();
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].item_id, "doc-a");
}

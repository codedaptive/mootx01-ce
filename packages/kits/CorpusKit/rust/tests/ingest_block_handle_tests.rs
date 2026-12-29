// codechi:test rit
//! Corpus ingest windows write through the block's own handle
//! (PERSISTENCEKIT_SPEC B-2a): the bundle window's removed-source clear,
//! bundle insert and Merkle rollup, and the vector window's add_payloads.
//! Their rows are therefore in the window's transaction on every backend,
//! PostgreSQL included. `BlockHandleOnlyStorage` refuses a write made through
//! the storage's outer handles while a block is open, so a window that still
//! wrote through `storage.row_store()` fails here.
//!
//! The wrapper is an InMemory storage, so `ingest_batch_import` takes its
//! serial path. These tests exercise serial windows with block-only handles;
//! they do not cover the SQLite sharded path's separate bundle-window loop.

use corpus_kit::{Corpus, EmbeddingModelConfig};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::test_support::BlockHandleOnlyStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, Storage};
use std::sync::Arc;
use uuid::Uuid;
use crate::serial::shared_lock;
use crate::reindex_batch_transaction_tests::{Probe, ProbeStorage};
use corpus_kit_providers::RandomIndexingProvider;
use std::sync::atomic::Ordering;

const NOW_MILLIS: i64 = 1_000_000_000;

fn items() -> Vec<(String, String, i64)> {
    vec![
        ("Cryptography secures communication using mathematical algorithms and keys.".into(),
         "source-crypto".into(), NOW_MILLIS),
        ("Machine learning trains neural networks on data without explicit rules.".into(),
         "source-ml".into(), NOW_MILLIS),
    ]
}

fn wrapped_corpus() -> (Corpus, Arc<dyn Storage>) {
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::InMemory,
    )));
    let wrapped: Arc<dyn Storage> = Arc::new(BlockHandleOnlyStorage::new(base.clone()));
    let corpus = Corpus::open(wrapped, EmbeddingModelConfig::Deterministic).expect("open corpus");
    (corpus, base)
}

#[test]
fn ingest_batch_windows_use_the_block_handle() {
    let _guard = shared_lock();
    let (corpus, base) = wrapped_corpus();
    corpus.ingest_batch(&items()).expect("ingest through the block's handle");
    assert!(base.row_store().count("chunks", None).unwrap() > 0);
    assert_eq!(base.row_store().count("corpus_metadata", None).unwrap(), 2);
    assert!(base.row_store().count("vectors", None).unwrap() > 0);
}

#[test]
fn ingest_batch_import_windows_use_the_block_handle() {
    let _guard = shared_lock();
    let (corpus, base) = wrapped_corpus();
    corpus.ingest_batch_import(&items()).expect("import through the block's handle");
    assert!(base.row_store().count("chunks", None).unwrap() > 0);
    assert_eq!(base.row_store().count("corpus_metadata", None).unwrap(), 2);
}

fn faulting_corpus(table: &'static str, model: EmbeddingModelConfig) -> (Corpus, Arc<dyn Storage>, Arc<Probe>) {
    let base: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(
        Uuid::new_v4(), BackendConfiguration::InMemory)));
    let probe = Arc::new(Probe::new(table));
    let faulting: Arc<dyn Storage> = Arc::new(ProbeStorage { inner: base.clone(), probe: probe.clone() });
    let wrapped: Arc<dyn Storage> = Arc::new(BlockHandleOnlyStorage::new(faulting));
    let corpus = Corpus::open(wrapped, model).unwrap();
    (corpus, base, probe)
}

/// SPEC § 2.40.0, INTERFACE:3404-3412, :3982; Swift IngestBlockGateTests.chunkWindowBlockIsGated.
#[test]
fn failed_chunk_window_does_not_fold_sources_or_counts() {
    let _guard = shared_lock();
    let (corpus, base, probe) = faulting_corpus("chunks", EmbeddingModelConfig::RandomIndexing {
        provider: Box::new(RandomIndexingProvider::new()),
    });
    let rows = base.row_store();
    let before: Vec<_> = rows.query("corpus_provider_counts", None, &[], None, None).unwrap()
        .into_iter().map(|row| row.values).collect();
    probe.armed.store(true, Ordering::SeqCst);
    assert!(corpus.ingest_batch(&items()).is_err());
    assert_eq!(probe.hits.load(Ordering::SeqCst), 2);
    assert_eq!(rows.count("chunks", None).unwrap(), 0);
    let ids = probe.chunk_ids.lock().unwrap().clone();
    assert_eq!(ids.len(), 2);
    assert!(corpus.source_ids_for_chunks(&ids).is_empty());
    let after: Vec<_> = rows.query("corpus_provider_counts", None, &[], None, None).unwrap()
        .into_iter().map(|row| row.values).collect();
    assert_eq!(after, before);
    probe.armed.store(false, Ordering::SeqCst);
    corpus.ingest_batch(&items()).unwrap();
    let counts = rows.query("corpus_provider_counts", None, &[], None, None).unwrap();
    assert_eq!(counts.len(), 1);
    assert_eq!(counts[0].get("doc_count"), Some(&persistence_kit::TypedValue::Int(2)));
}

/// SPEC § 2.40.0, INTERFACE:3404-3412, :3982; Swift IngestBlockGateTests.vectorWindowBlockIsGated.
#[test]
fn failed_vector_window_keeps_chunks_and_rolls_back_vectors() {
    let _guard = shared_lock();
    let (corpus, base, probe) = faulting_corpus("vectors", EmbeddingModelConfig::Deterministic);
    probe.armed.store(true, Ordering::SeqCst);
    assert!(corpus.ingest_batch(&items()).is_err());
    assert_eq!(probe.hits.load(Ordering::SeqCst), 2);
    assert!(base.row_store().count("chunks", None).unwrap() > 0);
    assert_eq!(base.row_store().count("vectors", None).unwrap(), 0);
}

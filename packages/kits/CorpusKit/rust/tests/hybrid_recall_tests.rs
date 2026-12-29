// codechi:test rit
// Tests for HybridRecall + CorpusKitSync manifest.
//
// INTELLECTUS LOCK: Tests that call bundle_store.insert (which emits
// corpuskit.ingest.* metrics) or recall (which emits corpuskit.recall.*
// metrics) hold the shared lock (tests/serial) for their entire duration.
// The manifest test and the limit-zero recall, which returns before it
// emits, do not need the lock.

use corpus_kit::{
    recall, BundleStore, CorpusKitSync,
    HybridRecallConfiguration, InvertedIndexStore,
};
use engram_lib::Engram;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use std::sync::Arc;
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// The substrate publishes conformance-gated, byte-identical
// Swift+Rust implementations of every primitive listed in
// docs/engineering/HARNESS_REFERENCE.md. If you
// need a SimHash, Hamming distance, OR-reduce, Fingerprint256 op,
// HammingNN top-K, HLC tick, AuditGate admit, MatrixDecay, audit-
// log fold, Bradley-Terry update, NMF, FFT, eigenvalue centrality,
// or any other substrate primitive, it's already in substrate-types,
// substrate-kernel, or substrate-ml. CI catches drift four ways.
// ─────────────────────────────────────────────────────────────────
use convergence_kit::{ConflictPolicy, SyncDirection};
use uuid::Uuid;
use synapsekit::VectorStore;

use crate::serial::shared_lock;

/// INTERFACE 1426, 1436-1437, 1450; twin HybridRecallTests.defaultsMatchDocumentedValues.
#[test]
fn defaults_match_documented_values() {
    let config = HybridRecallConfiguration::default();
    assert_eq!(config.vector_weight, 0.6);
    assert_eq!(config.keyword_weight, 0.4);
    assert_eq!(config.rrf_k, 60.0);
    assert_eq!(config.mmr_lambda, None);
}

#[test]
fn ragkitsync_manifest_shape_matches_swift() {
    // Does not call insert or recall — no lock required.
    let manifest = CorpusKitSync::manifest("test-zone");
    assert_eq!(manifest.kit_id, "CorpusKit");
    // Version 2: the synced shape gained `corpus_erasures` (Playground Rule 8).
    assert_eq!(manifest.schema_version, 2);
    assert_eq!(manifest.zone_identifier, "test-zone");
    assert_eq!(manifest.tables.len(), 2);
    let table = |name: &str| {
        manifest
            .tables
            .iter()
            .find(|t| t.name == name)
            .unwrap_or_else(|| panic!("manifest has no {name} table"))
    };
    let chunks_table = table("chunks");
    assert_eq!(chunks_table.primary_key_column, "id");
    assert_eq!(chunks_table.direction, SyncDirection::Bidirectional);
    assert_eq!(chunks_table.conflict_policy, ConflictPolicy::AppendOnly);
    assert!(!chunks_table.allows_tombstones);
    // G9: the erasure fact replicates as its own row.
    let erasures_table = table("corpus_erasures");
    assert_eq!(erasures_table.primary_key_column, "id");
    assert_eq!(erasures_table.direction, SyncDirection::Bidirectional);
    assert_eq!(erasures_table.conflict_policy, ConflictPolicy::AppendOnly);
    assert!(!erasures_table.allows_tombstones);
}

/// SPEC B-4, C-5; twin HybridRecallTests.swift mixed-case UUID fusion row.
#[test]
fn mixed_case_uuids_fuse_both_recall_lanes() {
    use corpus_kit::{Chunk, default_keyword_tokens};
    use queuekit::HLC;
    use std::collections::BTreeMap;

    let _guard = shared_lock();
    let storage = || Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>;
    let vectors = VectorStore::open_shared(storage()).expect("vector store");
    let bundles = BundleStore::open(storage()).expect("bundle store");
    let index = InvertedIndexStore::open_for_storage(&storage()).expect("inverted index");
    let id = Uuid::parse_str("abcdef12-abcd-4abc-8abc-abcdef123456").unwrap();
    let chunk = Chunk::new(id, "source", 0, 14, "alpha document", HLC {
        physical_time: 1_000, logical_count: 0, node_id: 1,
    }, BTreeMap::new());
    bundles.insert(&[chunk], 1_000).expect("insert chunk");
    index.index(&id.to_string(), &default_keyword_tokens("alpha document")).expect("index");
    let probe = Engram::new(1, 0, 0, 0);
    vectors.add_vector(&id.to_string().to_uppercase(), &probe, "test-model", "1.0", 0).expect("vector");

    let hits = recall(&probe, "alpha", "test-model", 5, &vectors, &index, &bundles,
        HybridRecallConfiguration::default()).expect("recall");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].chunk.id, id);
    assert!(hits[0].keyword_score.is_some());
    assert!(hits[0].vector_score.is_some());
}

#[test]
fn hybrid_recall_with_limit_zero_returns_empty() {
    // limit == 0 returns early before any emit-capable call — no lock required.
    let vector_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let vector_store = VectorStore::open_shared(vector_storage).expect("vector store");
    let bundle_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let bundle_store = BundleStore::open(bundle_storage).expect("bundle store");
    // Empty inverted index (limit==0 returns before the keyword lane is consulted).
    let inverted_index = InvertedIndexStore::open_for_storage(&(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>))
        .expect("open inverted index");
    let probe = Engram::new(0, 0, 0, 0);
    let results = recall(
        &probe,
        "anything",
        "test-model",
        0,
        &vector_store,
        &inverted_index,
        &bundle_store,
        HybridRecallConfiguration::default(),
    )
    .expect("recall");
    assert!(results.is_empty());
}

#[test]
fn hybrid_recall_empty_corpus_returns_empty() {
    let _guard = shared_lock();
    let vector_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let vector_store = VectorStore::open_shared(vector_storage).expect("vector store");
    let bundle_storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let bundle_store = BundleStore::open(bundle_storage).expect("bundle store");
    // Empty inverted index — no chunks ingested, corpus is empty.
    let inverted_index = InvertedIndexStore::open_for_storage(&(Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())) as Arc<dyn Storage>))
        .expect("open inverted index");
    let probe = Engram::new(0xFF, 0, 0, 0);
    let results = recall(
        &probe,
        "alpha",
        "test-model",
        5,
        &vector_store,
        &inverted_index,
        &bundle_store,
        HybridRecallConfiguration::default(),
    )
    .expect("recall");
    assert!(results.is_empty());
}

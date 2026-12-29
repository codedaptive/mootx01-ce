// Content engine tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup content_engine_tests's child test modules share; one file keeps the helpers they share.
//! Canonical-ID engine coverage.

use corpus_kit::corpus_provider_counts_store::{CorpusProviderCountsStore, PersistedCountsReference};
use corpus_kit::{
    content_digest, ContentIndexJob, CorpusContentChange, CorpusContentConfiguration,
    CorpusContentEngine, CorpusContentId, CorpusContentRecord, CorpusContentSource,
    CorpusContentStore, CorpusDocumentStore, CorpusIndexStateStore, CorpusIndexUnitPolicy,
    CorpusKitError, CorpusOperatingMode, CorpusPathReason, EmbeddingModelConfig,
    TrainingPathDecision,
};
use persistence_kit::database_inventory::capture_inventory;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::SqliteStorage;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, Storage, StoragePredicate, TypedValue,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;
use uuid::Uuid;

use crate::common;
use crate::scratch;
use crate::serial::shared_lock;
use scratch::ScratchDir;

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
    crate::common::schema_store::migrate_standalone_profile(storage.as_ref(), passages);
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

fn item_ids(storage: &Arc<dyn Storage>, table: &str, column: &str) -> BTreeSet<String> {
    let rows = storage
        .row_store()
        .query(table, None, &[], None, None)
        .expect("query");
    rows.iter()
        .filter_map(|row| match row.get(column) {
            Some(TypedValue::Text(v)) => Some(v.clone()),
            _ => None,
        })
        .collect()
}

/// Static attached-source stand-in.
struct StaticContentSource {
    records: Vec<CorpusContentRecord>,
}

impl CorpusContentSource for StaticContentSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        Ok(self.records.iter().find(|r| r.id == id).cloned())
    }

    fn changes(
        &self,
        _cursor: Option<&str>,
        _limit: usize,
    ) -> Result<corpus_kit::CorpusContentChangeBatch, CorpusKitError> {
        Ok(corpus_kit::CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        let mut ids: Vec<String> = self.records.iter().map(|r| r.id.clone()).collect();
        ids.sort();
        Ok(ids)
    }
}

// ── Training-path decision seam ──────────────────────────────────────────────
//
// These tests exercise the counts path / corpus path dispatch.
// They use the `training_path_decisions()` seam getter to assert the branch
// taken, without re-reading corpus text.

// A source backed by a shared mutable map; tests mutate it to add/remove records.
//
// `fetch_count` is an atomic counter incremented on every `record()` call.
// Tests that measure the two-directional gate use `reset_fetch_count()`
// immediately before the train call under observation, then read `fetch_count()`
// afterwards to verify that exactly the expected number of bodies were paged.
struct MutableSource {
    records: Mutex<BTreeMap<String, CorpusContentRecord>>,
    fetch_count: AtomicUsize,
}

// The counter and remove helpers serve the trainable-slot
// tests; some methods are unused in the default build.
#[allow(dead_code)]
impl MutableSource {
    fn new() -> Arc<Self> {
        Arc::new(Self { records: Mutex::new(BTreeMap::new()), fetch_count: AtomicUsize::new(0) })
    }

    /// Returns the total number of `record()` calls since the last reset.
    fn fetch_count(&self) -> usize {
        self.fetch_count.load(Ordering::SeqCst)
    }

    /// Resets the fetch counter to zero. Call immediately before the train
    /// call under measurement so only that call's body-page traffic is counted.
    fn reset_fetch_count(&self) {
        self.fetch_count.store(0, Ordering::SeqCst);
    }

    fn put(&self, id: &str, text: &str) {
        let mut r = self.records.lock().unwrap();
        r.insert(
            id.to_string(),
            CorpusContentRecord {
                id: id.to_string(),
                revision: 1,
                digest: content_digest(text),
                text: text.to_string(),
                filed_at_millis: 1_000,
                dense_composition_text: None,
                ssc_facts: None, // supplied by GLK layer (schema 19)
            },
        );
    }

    fn remove(&self, id: &str) {
        self.records.lock().unwrap().remove(id);
    }
}

impl CorpusContentSource for MutableSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        // Increment on every body-fetch so tests can measure source traffic.
        self.fetch_count.fetch_add(1, Ordering::SeqCst);
        Ok(self.records.lock().unwrap().get(id).cloned())
    }

    fn changes(
        &self,
        _cursor: Option<&str>,
        _limit: usize,
    ) -> Result<corpus_kit::CorpusContentChangeBatch, CorpusKitError> {
        Ok(corpus_kit::CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        let r = self.records.lock().unwrap();
        let mut ids: Vec<String> = r.keys().cloned().collect();
        ids.sort();
        Ok(ids)
    }
}

// A source that always returns None for record() — simulates a dead source.
#[allow(dead_code)]
struct NilSource {
    ids: Vec<String>,
}

impl CorpusContentSource for NilSource {
    fn record(&self, _id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        Ok(None)
    }

    fn changes(
        &self,
        _cursor: Option<&str>,
        _limit: usize,
    ) -> Result<corpus_kit::CorpusContentChangeBatch, CorpusKitError> {
        Ok(corpus_kit::CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        Ok(self.ids.clone())
    }
}

fn open_attached_engine(
    storage: &Arc<dyn Storage>,
    source: Arc<dyn CorpusContentSource>,
    models: Vec<EmbeddingModelConfig>,
) -> CorpusContentEngine {
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .unwrap();
    crate::common::schema_store::migrate_attached_profile(storage.as_ref());
    CorpusContentEngine::open(Arc::clone(storage), config, source, models).expect("open engine")
}

// ── Embedded-query float reads ──

/// A deterministic 8-d direction per text (FNV-1a of the bytes spread over
/// eight components), so distinct texts have distinct, non-orthogonal cosines.
struct SpreadProvider {
    model: String,
}
impl synapsekit::EmbeddingProvider for SpreadProvider {
    fn model_id(&self) -> &str { &self.model }
    fn model_version(&self) -> &str { "1.0.0" }
    fn embed(&self, _text: &str) -> Result<engram_lib::Engram, synapsekit::SynapseKitError> {
        Ok(engram_lib::Engram::ZERO)
    }
    fn embed_float(&self, text: &str) -> Result<Vec<f32>, synapsekit::SynapseKitError> {
        let mut hash = text.bytes().fold(14_695_981_039_346_656_037u64, |acc, b| {
            (acc ^ b as u64).wrapping_mul(1_099_511_628_211)
        });
        let mut v = vec![0.0f32; 8];
        for value in v.iter_mut() {
            *value = (hash & 0xFF) as f32 / 255.0 + 0.1;
            hash >>= 8;
        }
        Ok(v)
    }
}

mod publication_race_source;
use publication_race_source::*;
mod engine_fixtures;
use engine_fixtures::*;

mod released_estate;
mod derived_keys_and_stale_jobs;
mod direct_counts_admission;
mod direct_checkpoint_rollback;
mod publication_post_snapshot;
mod publication_pre_snapshot;
mod reindex_and_remove;
#[cfg(feature = "standalone-passages")]
mod passages;
mod attached_and_claims;
mod provider_reconcile;
mod training_unresolved;
mod training_fold_safe;
mod embedded_query;
mod scoped_dense_reads;

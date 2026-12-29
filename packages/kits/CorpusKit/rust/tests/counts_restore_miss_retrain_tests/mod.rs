// Counts restore-miss retrain tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup counts_restore_miss_retrain_tests's child test modules share; one file keeps the helpers they share.
//! Counts restore misses and forced counts-path publication (S-158, B-22),
//! Rust port.
//!
//! An established RandomIndexing slot (trained digest, basis row present)
//! whose maintained counts cannot be restored (no counts row under the current
//! key, the empty invalidation sentinel, or a counts frame from another codec
//! version) must be retrained from the corpus, forced or not, and must record
//! `Corpus(NoCountsRow)`. The status poll (`basis_retrain_owed`) reports a
//! missing counts row as owed with no growth threshold. A basis row that is
//! absent while the in-memory digest is still set records `Corpus(FirstTrain)`.
//!
//! Setup S: attached engine, the stock RI slot, N = 50 records (the young-basis
//! threshold, so the post-ingest settle never fires), trained by a first
//! `train_trainable_slots`;
//! M = 10 extra records where used (below the growth gate of 25, so the growth
//! clause of the owed check never fires). Damage is applied by raw row edits
//! through the storage; the tests call public API only.

use corpus_kit::corpus_provider_counts_store::{
    CorpusProviderCountsStore, PersistedCounts, INVALIDATED_COUNTS_SENTINEL,
};
use corpus_kit::{
    content_digest, BasisStore, CorpusContentConfiguration, CorpusContentEngine,
    CorpusContentId, CorpusContentRecord, CorpusContentSource, CorpusIndexStateStore, CorpusIndexUnitPolicy,
    CorpusKitError, CorpusOperatingMode, CorpusPathReason, EmbeddingModelConfig,
    TrainingPathDecision,
};
use corpus_kit_providers::{RandomIndexingProvider, BASIS_FORMAT_VERSION};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, Storage, StoragePredicate, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// Deterministic epoch-millis; never the wall clock.
const NOW: i64 = 1_700_000_000_000;
const RI_MODEL_ID: &str = "random-indexing-v1";
const RI_MODEL_VERSION: &str = "1.1.0";
/// Stable basis: equal to `PER_DOC_AUTO_RETRAIN_STABLE_CHUNK_THRESHOLD`.
const N: usize = 50;
/// Extra records: below `BASIS_RETRAIN_GROWTH_FLOOR` (25).
const M: usize = 10;

// ── Storage, source, engine ────────────────────────────────────────────────

fn in_memory_storage() -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory);
    Arc::new(InMemoryStorage::new(config))
}

/// A source backed by a shared mutable map, so a test can add records after
/// the engine is open.
struct MutableSource {
    records: Mutex<BTreeMap<String, CorpusContentRecord>>,
}

impl MutableSource {
    fn new() -> Arc<Self> {
        Arc::new(Self { records: Mutex::new(BTreeMap::new()) })
    }

    fn put(&self, id: &str, text: &str) {
        self.records.lock().unwrap().insert(
            id.to_string(),
            CorpusContentRecord {
                id: id.to_string(),
                revision: 1,
                digest: content_digest(text),
                text: text.to_string(),
                filed_at_millis: 1_000,
                dense_composition_text: None,
                ssc_facts: None,
            },
        );
    }
}

impl CorpusContentSource for MutableSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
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
        Ok(self.records.lock().unwrap().keys().cloned().collect())
    }
}

fn ri_config() -> EmbeddingModelConfig {
    EmbeddingModelConfig::RandomIndexing { provider: Box::new(RandomIndexingProvider::new()) }
}

fn open_attached_engine(
    storage: &Arc<dyn Storage>,
    source: Arc<dyn CorpusContentSource>,
) -> CorpusContentEngine {
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Attached,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .unwrap();
    crate::common::schema_store::migrate_attached_profile(storage.as_ref());
    CorpusContentEngine::open(Arc::clone(storage), config, source, vec![ri_config()])
        .expect("open engine")
}

fn record_id(i: usize) -> String {
    format!("rec-{i:03}")
}

/// Varied vocabulary so the RI basis has real co-occurrence structure.
fn record_text(i: usize) -> String {
    format!(
        "record {i} topic{} subject{} shared alpha beta word{}",
        i % 7,
        i % 11,
        i % 5
    )
}

fn seed(source: &MutableSource, range: std::ops::Range<usize>) {
    for i in range {
        source.put(&record_id(i), &record_text(i));
    }
}

/// Setup S: N records, trained once by a first (untrained, so corpus-path)
/// `train_trainable_slots`.
fn setup_s() -> (Arc<dyn Storage>, Arc<MutableSource>, CorpusContentEngine) {
    let storage = in_memory_storage();
    let source = MutableSource::new();
    seed(&source, 0..N);
    let engine =
        open_attached_engine(&storage, Arc::clone(&source) as Arc<dyn CorpusContentSource>);
    // Trained directly, not through `reindex`: the reindex also embeds every
    // record, which these gates do not read and which costs setup time.
    engine.train_trainable_slots(NOW, false).expect("setup S: train the RI slot");
    assert!(
        counts_store(&storage).load(RI_MODEL_ID, RI_MODEL_VERSION).unwrap().is_some(),
        "setup S: training wrote the RI counts row"
    );
    assert!(
        BasisStore::new(Arc::clone(&storage))
            .load(RI_MODEL_ID, RI_MODEL_VERSION)
            .unwrap()
            .is_some(),
        "setup S: training wrote the RI basis row"
    );
    (storage, source, engine)
}

/// Admits records `range` through the ordinary ingest path (`index_content`).
fn admit(engine: &CorpusContentEngine, source: &MutableSource, range: std::ops::Range<usize>) {
    for i in range {
        source.put(&record_id(i), &record_text(i));
        engine.index_content(&record_id(i), NOW + i as i64).expect("index_content");
    }
}

// ── Raw damage and reads ───────────────────────────────────────────────────

fn counts_store(storage: &Arc<dyn Storage>) -> CorpusProviderCountsStore {
    CorpusProviderCountsStore::new(Arc::clone(storage))
}

/// Raw test-local delete of the RI counts row under the current key. Term
/// payload rows are left as the damage leaves them.
fn delete_counts_row(storage: &Arc<dyn Storage>) {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new("corpus_provider_counts", "model_id"),
            TypedValue::Text(RI_MODEL_ID.to_string()),
        ),
        StoragePredicate::Eq(
            Column::new("corpus_provider_counts", "model_version"),
            TypedValue::Text(RI_MODEL_VERSION.to_string()),
        ),
    ]);
    let deleted = storage
        .row_store()
        .delete("corpus_provider_counts", &predicate)
        .expect("delete counts row");
    assert_eq!(deleted, 1, "setup: exactly one RI counts row deleted");
    assert!(
        counts_store(storage).load(RI_MODEL_ID, RI_MODEL_VERSION).unwrap().is_none(),
        "setup: counts row is gone"
    );
}

/// Rewrites the RI counts row's blob, keeping its anchors.
fn rewrite_counts_blob(storage: &Arc<dyn Storage>, rewrite: impl FnOnce(Vec<u8>) -> Vec<u8>) {
    let store = counts_store(storage);
    let row = store
        .load(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("load counts")
        .expect("counts row present before rewrite");
    store
        .upsert(&PersistedCounts {
            model_id: row.model_id.clone(),
            model_version: row.model_version.clone(),
            counts: rewrite(row.counts.clone()),
            document_count: row.document_count,
            vocab_size: row.vocab_size,
            updated_at_millis: row.updated_at_millis,
        })
        .expect("upsert rewritten counts");
}

/// Overwrites the counts blob with the empty invalidation sentinel.
fn write_sentinel(storage: &Arc<dyn Storage>) {
    rewrite_counts_blob(storage, |_| INVALIDATED_COUNTS_SENTINEL.to_vec());
}

fn pending_reference_count(storage: &Arc<dyn Storage>) -> usize {
    counts_store(storage)
        .references(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("references")
        .iter()
        .filter(|r| !r.is_subsumed())
        .count()
}

/// The comparable counts state: blob bytes, documentCount, vocabSize and the
/// model's term payloads (sorted by term).
#[derive(Debug, PartialEq, Eq)]
struct CountsSnapshot {
    counts: Vec<u8>,
    document_count: usize,
    vocab_size: usize,
    term_payloads: Vec<(String, Vec<u8>)>,
}

fn counts_snapshot(storage: &Arc<dyn Storage>) -> CountsSnapshot {
    let store = counts_store(storage);
    let row = store
        .load(RI_MODEL_ID, RI_MODEL_VERSION)
        .expect("load counts")
        .expect("counts row present");
    let mut term_payloads = store.load_term_payloads(RI_MODEL_ID).expect("term payloads");
    term_payloads.sort();
    CountsSnapshot {
        counts: row.counts,
        document_count: row.document_count,
        vocab_size: row.vocab_size,
        term_payloads,
    }
}

/// Clean retrain: a fresh storage and engine over records `0..count`, trained
/// once the same way setup S trains.
fn clean_retrain_snapshot(count: usize) -> CountsSnapshot {
    let storage = in_memory_storage();
    let source = MutableSource::new();
    seed(&source, 0..count);
    let engine =
        open_attached_engine(&storage, Arc::clone(&source) as Arc<dyn CorpusContentSource>);
    engine.train_trainable_slots(NOW, false).expect("clean retrain");
    counts_snapshot(&storage)
}

fn ri_decision(engine: &CorpusContentEngine) -> Option<TrainingPathDecision> {
    engine.training_path_decisions().get(RI_MODEL_ID).cloned()
}

const NO_COUNTS_ROW: TrainingPathDecision = TrainingPathDecision::Corpus(CorpusPathReason::NoCountsRow);

/// Sets the counts frame's version byte (offset 4, after the 4-byte magic) to
/// the previous codec version: a stale frame.
fn write_stale_frame(storage: &Arc<dyn Storage>) {
    rewrite_counts_blob(storage, |mut counts| {
        assert!(counts.len() > 4, "setup: counts blob carries a frame header");
        counts[4] = BASIS_FORMAT_VERSION.wrapping_sub(1);
        counts
    });
}

mod counts_path;
mod missing_and_pending;
mod sentinel_and_stale;
mod forced_parity_and_controls;

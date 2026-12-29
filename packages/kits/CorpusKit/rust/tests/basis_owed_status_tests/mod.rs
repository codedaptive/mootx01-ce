// Basis-owed status tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup basis_owed_status_tests's child test modules share; one file keeps the helpers they share.
//! The drain-status "is a basis retrain owed" check runs on every status poll.
//! It must read only the persisted basis's trained count (never the basis
//! payload) and count indexed rows with one aggregate (never read the state
//! rows), and it must answer exactly what the full-load computation answers.
//!
//! What is tested:
//!   1. The owed answer equals the reference (full `BasisStore::load` + every
//!      index-state row) in each state: never trained, basis row missing,
//!      trained and not grown, trained and grown past the gate.
//!   2. Read counters on the storage: polling the check reads zero basis
//!      payload rows and zero index-state rows (and a control `load` does
//!      read payload rows, so the counter is live).
//!
//! Storage: on-disk SQLite, the backend production uses; in memory in `meta_reads.rs`.

use corpus_kit::content_digest;
use corpus_kit::{
    BasisStore, CorpusContentChangeBatch, CorpusContentConfiguration, CorpusContentEngine,
    CorpusContentId, CorpusContentRecord, CorpusContentSource, CorpusIndexUnitPolicy,
    CorpusKitError, CorpusOperatingMode, EmbeddingModelConfig,
};
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::{
    BackendConfiguration, EstateConfiguration, IsolationLevel, OrderClause, RowHandle,
    RowStore, SchemaDeclaration, SchemaKitRenameOutcome, SqliteStorage, Storage,
    StorageObserver, StoragePredicate, StorageResult, StorageRow,
    StorageTransaction, TypedValue,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use uuid::Uuid;

/// Deterministic epoch-millis shared across all tests. Never SystemTime::now().
const NOW_MILLIS: i64 = 1_755_000_000_000;
const RI_MODEL_ID: &str = "random-indexing-v1";
/// The feed-cursor sentinel row id the engine keeps in `corpus_index_state`
/// (not a content row; excluded from every indexed count).
const FEED_CURSOR_ROW_ID: &str = "\u{1F}feed";

struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// ── Source and engine ───────────────────────────────────────────────────────

struct MapSource {
    records: Mutex<BTreeMap<String, CorpusContentRecord>>,
}

impl MapSource {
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

impl CorpusContentSource for MapSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        Ok(self.records.lock().unwrap().get(id).cloned())
    }
    fn changes(&self, _c: Option<&str>, _l: usize) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        Ok(CorpusContentChangeBatch::empty())
    }
    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        Ok(self.records.lock().unwrap().keys().cloned().collect())
    }
    fn active_content_ids_limited(&self, limit: usize) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        let mut ids = self.active_content_ids()?;
        ids.truncate(limit);
        Ok(ids)
    }
}

fn make_engine(storage: Arc<dyn Storage>, source: Arc<MapSource>) -> CorpusContentEngine {
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("configuration");
    CorpusContentEngine::open(
        storage,
        config,
        source as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::new()),
        }],
    )
    .expect("engine open")
}

fn seed(source: &MapSource, count: usize) {
    for i in 0..count {
        source.put(&format!("owed-{i:03}"), &format!("owed corpus row {i} alpha beta"));
    }
}

// ── Reference: the full-load computation the check must agree with ─────────

/// `(model_version, Option<trained count>)` for the RI slot, read by the full
/// `BasisStore::load` path against a plain (uncounted) view of the same file.
fn reference_basis(storage: &Arc<dyn Storage>) -> (String, Option<usize>) {
    let rows = storage
        .row_store()
        .query("corpus_provider_basis", None, &[], None, None)
        .expect("basis rows");
    let version = match rows.first().and_then(|r| r.get("model_version")) {
        Some(TypedValue::Text(v)) => v.clone(),
        _ => String::new(),
    };
    let loaded = BasisStore::new(Arc::clone(storage))
        .load(RI_MODEL_ID, &version)
        .expect("load")
        .map(|b| b.trained_chunk_count);
    (version, loaded)
}

/// Rows in `corpus_index_state` other than the feed-cursor sentinel, by reading
/// every row, the full-load path the check avoids.
fn reference_indexed_count(storage: &Arc<dyn Storage>) -> usize {
    storage
        .row_store()
        .query("corpus_index_state", None, &[], None, None)
        .expect("state rows")
        .iter()
        .filter(|r| !matches!(r.get("content_id"), Some(TypedValue::Text(id)) if id == FEED_CURSOR_ROW_ID))
        .count()
}

/// Mirrors `CorpusContentEngine::BASIS_RETRAIN_GROWTH_FLOOR` — documents the
/// corpus must grow by before a retrain is owed (the larger of this and 10%).
const GROWTH_FLOOR: usize = 25;

/// The owed decision computed from a full basis load and a
/// full state read, for a slot that has a non-empty digest.
fn reference_owed(storage: &Arc<dyn Storage>) -> bool {
    let (_, trained) = reference_basis(storage);
    let Some(trained) = trained else { return true };
    let count = reference_indexed_count(storage);
    let gate = GROWTH_FLOOR.max((trained as f64 * 0.10).ceil() as usize);
    count.saturating_sub(trained) >= gate
}

mod counting_storage;
use counting_storage::*;
mod counting_transaction;
use counting_transaction::*;

mod meta_reads;
mod owed_answer;
mod read_counts;

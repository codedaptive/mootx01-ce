// Shadow swap corpus tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup shadow_swap_corpus_tests's child test modules share; one file keeps the helpers they share.
//! shadow_swap_corpus_tests
//!
//!
//! Three scenarios:
//!
//!   Two consecutive reindex passes on a corpus with a trainable RI slot:
//!       (a) first reindex trains, writes gen-1 vectors, publishes serving_gen=1;
//!       (b) second reindex writes gen-2 vectors, publishes serving_gen=2, and
//!           leaves gen-1 rows on-disk as pending-reclaim (total = 12 rows).
//!
//!       Why two passes: index_content skips RI vectors while the slot has no
//!       persisted basis (not yet trained). The first reindex trains the basis
//!       and writes gen-1 vectors; the second performs the full superseded-
//!       generation cycle.
//!
//!   BM25 recall unchanged at engine level: the same keyword query before
//!       and after reindex returns the same item set. The swap replaces vector
//!       representations without disturbing the inverted index.
//!
//!   Reindex failure path: when the content source fails mid-reindex
//!       (after begin_shadow_generation but before the publish transaction),
//!       the error propagates and the published generation continues
//!       serving (serving_generation stays at the prior value).
//!
//! Storage: on-disk SQLite (RAII temp dir) — the same backend production uses.
//! InMemoryStorage hides SQLite round-trip decode bugs and is not used here.

use corpus_kit::{
    CorpusContentConfiguration, CorpusContentEngine, CorpusContentId,
    CorpusContentRecord, CorpusContentSource, CorpusContentChangeBatch, CorpusKitError,
    CorpusOperatingMode, CorpusIndexUnitPolicy, EmbeddingModelConfig, RetrainingBudget,
};
use corpus_kit::content_digest;
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, SqliteStorage, Storage,
    StoragePredicate, TypedValue,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, Ordering};
use uuid::Uuid;

/// Vector rows the RI slot writes per item: the engram row always; the float
/// row (vector_index 1).
const LANES_PER_ITEM: usize = 2;

// ── Constants ──────────────────────────────────────────────────────────────

/// Deterministic epoch-millis shared across all tests. Never SystemTime::now().
const NOW_MILLIS: i64 = 1_755_000_000_000;

/// Model ID for the RandomIndexing slot (must match what the provider returns).
const RI_MODEL_ID: &str = "random-indexing-v1";

// ── RAII temp dir ──────────────────────────────────────────────────────────

/// RAII guard: removes the temp directory on drop.
struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Create a per-test temp dir and return `(storage, _guard)`.
/// The SQLite file lives at `<tmpdir>/shadow-swap-<uuid>.sqlite3`.
fn make_scratch_storage() -> (Arc<dyn Storage>, TempDir) {
    let dir = std::env::temp_dir().join(format!("shadow-swap-rs-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir
        .join(format!("shadow-swap-{}.sqlite3", Uuid::new_v4()))
        .to_string_lossy()
        .into_owned();
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    );
    let storage: Arc<dyn Storage> =
        Arc::new(SqliteStorage::new(config).expect("open SQLite storage"));
    (storage, TempDir(dir))
}

// ── FaultSource ─────────────────────────────────────────────────────────────

/// `CorpusContentSource` backed by an in-memory map.
/// Can be armed to fail on the next `record()` call (simulates a mid-reindex
/// source failure, in the reindex failure-path scenario).
struct FaultSource {
    records: Mutex<BTreeMap<String, CorpusContentRecord>>,
    /// When true, the next `record()` call returns `Err` and resets the flag.
    fail_on_next_record: AtomicBool,
    last_requested_limit: Mutex<Option<usize>>,
    cancel_after_reads: Mutex<Option<(RetrainingBudget, usize)>>,
}

impl FaultSource {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            records: Mutex::new(BTreeMap::new()),
            fail_on_next_record: AtomicBool::new(false),
            last_requested_limit: Mutex::new(None),
            cancel_after_reads: Mutex::new(None),
        })
    }

    /// Insert or replace a record. Revision is always 1 (tests don't exercise
    /// revision tracking; only the digest matters for coverage idempotence).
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

    /// Arm the source to fail on the next `record()` call. The flag is
    /// single-use (reset on consumption).
    fn arm_fault(&self) {
        self.fail_on_next_record.store(true, Ordering::SeqCst);
    }
}

impl CorpusContentSource for FaultSource {
    fn record(&self, id: &str) -> Result<Option<CorpusContentRecord>, CorpusKitError> {
        {
            let mut cancellation = self.cancel_after_reads.lock().unwrap();
            if let Some((budget, remaining)) = cancellation.as_mut() {
                *remaining -= 1;
                if *remaining == 0 { budget.cancel(); *cancellation = None; }
            }
        }
        // Consume the fault flag atomically: if armed, fail once and disarm.
        if self.fail_on_next_record.swap(false, Ordering::SeqCst) {
            return Err(CorpusKitError::StoreUnavailable(
                "FaultSource: forced record() failure for c3 test".into(),
            ));
        }
        Ok(self.records.lock().unwrap().get(id).cloned())
    }

    fn changes(
        &self,
        _cursor: Option<&str>,
        _limit: usize,
    ) -> Result<CorpusContentChangeBatch, CorpusKitError> {
        // Reindex tests go through active_content_ids + record(), not the feed.
        Ok(CorpusContentChangeBatch::empty())
    }

    fn active_content_ids(&self) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        let r = self.records.lock().unwrap();
        let mut ids: Vec<String> = r.keys().cloned().collect();
        ids.sort();
        Ok(ids)
    }

    fn active_content_ids_limited(&self, limit: usize) -> Result<Vec<CorpusContentId>, CorpusKitError> {
        *self.last_requested_limit.lock().unwrap() = Some(limit);
        let mut ids = self.active_content_ids()?;
        ids.truncate(limit);
        Ok(ids)
    }
}

// ── Storage inspection helpers ──────────────────────────────────────────────

/// Read `serving_generation` for `model_id` from the `vector_generations` table.
/// Returns `None` when no registry row exists (canonical initial state — no swap
/// has occurred yet).
fn serving_generation(storage: &dyn Storage, model_id: &str) -> Option<i64> {
    let rows = storage
        .row_store()
        .query(
            "vector_generations",
            Some(&StoragePredicate::Eq(
                Column::new("vector_generations", "model_id"),
                TypedValue::Text(model_id.to_string()),
            )),
            &[],
            Some(1),
            None,
        )
        .expect("query vector_generations");
    let row = rows.first()?;
    match row.get("serving_generation") {
        Some(TypedValue::Int(v)) => Some(*v),
        Some(TypedValue::Text(s)) => s.parse().ok(),
        _ => None,
    }
}

/// Count ALL rows in `vectors` for `model_id`, regardless of generation.
/// Includes both serving and pending-reclaim rows.
fn vector_row_count(storage: &dyn Storage, model_id: &str) -> usize {
    storage
        .row_store()
        .query(
            "vectors",
            Some(&StoragePredicate::Eq(
                Column::new("vectors", "model_id"),
                TypedValue::Text(model_id.to_string()),
            )),
            &[],
            None,
            None,
        )
        .expect("query vectors")
        .len()
}

// ── Engine factory ──────────────────────────────────────────────────────────

/// Build a `CorpusContentEngine` in standalone whole-content mode with one
/// RandomIndexing (trainable) slot over a custom `FaultSource`.
fn make_ri_engine(
    storage: Arc<dyn Storage>,
    source: Arc<FaultSource>,
) -> CorpusContentEngine {
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("RI engine configuration");

    CorpusContentEngine::open(
        storage,
        config,
        source as Arc<dyn CorpusContentSource>,
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::new()),
        }],
    )
    .expect("RI engine open")
}

mod generations;
mod failures;
mod retrain_progress;

// Shadow reclaim guard engine tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup shadow_reclaim_guard_engine_tests's child test modules share; one file keeps the helpers they share.
//! shadow_reclaim_guard_engine_tests
//!
//! Tests for CorpusKit SPEC B-30: an owning job ends every
//! building shadow it owns. The engine reindex owns the model ID of every
//! trainable slot; here that is one RandomIndexing slot, `random-indexing-v1`.
//! A building shadow of a model no slot owns is never acted on.
//!
//! Vectors (CORPUSKIT_SPEC B-30; CORPUSKIT_INTERFACE "Owned building shadows"):
//!
//!   T1  engine resume. A completed reindex finds the orphan a stopped process
//!       left at G = S + 1 and publishes G, not G + 1. No owned model stays
//!       building, the ghost row is not served, and every active document is
//!       served at G.
//!   T2  engine abandon. A budget-skipped reindex (document limit below the
//!       corpus size) abandons the orphan. No owned model stays building, the
//!       serving generation stays at S, and no row remains at G.
//!   T3  foreign shadow. An orphan for a model no slot owns survives a completed
//!       reindex and is still listed building at its G. This is a guard test: it
//!       checks that the reindex leaves a shadow it does not own alone.
//!   T5  skip path abandon failure. A budgeted reindex whose training is
//!       cancelled takes the skip path in `reindex_impl`, and the abandon of the
//!       shadow that pass began fails. The abandon's error is returned, not the
//!       skip report: a report over a shadow left building would hide it. The
//!       fresh estate has no orphan, because this pass begins the shadow itself,
//!       so `settle_owned_shadows` has nothing owned to retry. Swift twin:
//!       `t5SkipPathAbandonFailureThrows`.
//!   T11 engine error after resume. A reindex that resumes the orphan and then
//!       fails inside its span ends the orphan, and the serving generation stays
//!       at S. The span guard in `reindex_impl` ends the shadow on that error, so
//!       this test does not depend on the settle in `settle_owned_shadows`.
//!   T12 engine error before resume. A reindex that finds the orphan and then
//!       fails before its span resumes it ends the orphan, and the serving
//!       generation stays at S. Only the settle in `settle_owned_shadows` ends the
//!       shadow here, so this test fails if that settle's abandon on error is
//!       missing.
//!
//! Every orphan is begun on the engine's own VectorStore. The estate is then
//! really reopened (a new SqliteStorage over the same file) before the owning
//! job runs, which is the restart the contract covers.
//!
//! Storage: on-disk SQLite (RAII temp dir), the backend production uses.

use corpus_kit::content_digest;
use corpus_kit::{
    CorpusContentChangeBatch, CorpusContentConfiguration, CorpusContentEngine, CorpusContentId,
    CorpusContentRecord, CorpusContentSource, CorpusIndexUnitPolicy, CorpusKitError,
    CorpusOperatingMode, EmbeddingModelConfig, RetrainingBudget, RetrainingSkipReason,
};
use corpus_kit_providers::RandomIndexingProvider;
use persistence_kit::{
    BackendConfiguration, Column, EstateConfiguration, IsolationLevel, OrderClause, RowHandle,
    RowStore, SchemaDeclaration, SchemaKitRenameOutcome, SqliteStorage, Storage,
    StorageError, StorageObserver, StoragePredicate, StorageResult, StorageRow,
    StorageTransaction, TypedValue,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use synapsekit::{VectorPayload, VectorStore};
use uuid::Uuid;

// ── Constants ──────────────────────────────────────────────────────────────

/// Deterministic epoch-millis shared by every test. Never SystemTime::now().
const NOW_MILLIS: i64 = 1_755_200_000_000;

/// The model ID of the one trainable slot (matches RandomIndexingProvider).
const RI_MODEL_ID: &str = "random-indexing-v1";

/// The item the orphan's stray write uses. It is not in the corpus, so no
/// owning job may leave a row for it at a served generation.
const GHOST_ITEM: &str = "ghost";

/// Three active documents: the corpus every reindex covers.
const CORPUS: [(&str, &str); 3] = [
    ("b30-a", "the quick brown fox jumped over the lazy dog"),
    ("b30-b", "machine learning and natural language processing"),
    ("b30-c", "cats and dogs are common household pets"),
];

// ── Scratch estate ─────────────────────────────────────────────────────────

/// Removes the scratch directory when the test ends, pass or fail.
struct TempDir(PathBuf);
impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A fresh on-disk estate. The configuration is kept so a reopen builds a new
/// SqliteStorage over the same file, the way a restarted process does.
fn scratch_configuration() -> (EstateConfiguration, TempDir) {
    let dir = std::env::temp_dir().join(format!("shadow-reclaim-engine-rs-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    let path = dir
        .join(format!("shadow-reclaim-{}.sqlite3", Uuid::new_v4()))
        .to_string_lossy()
        .into_owned();
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 },
    );
    (config, TempDir(dir))
}

/// Open a new SqliteStorage over the estate file.
fn open_storage(config: &EstateConfiguration) -> Arc<dyn Storage> {
    Arc::new(SqliteStorage::new(config.clone()).expect("open SQLite storage"))
}

// ── Engine factory ─────────────────────────────────────────────────────────

/// Build a standalone whole-content engine with one RandomIndexing (trainable)
/// slot. Called once before the restart and once after it.
fn make_ri_engine(storage: Arc<dyn Storage>, source: &Arc<Source>) -> CorpusContentEngine {
    make_ri_engine_over(storage, Arc::clone(source) as Arc<dyn CorpusContentSource>)
}

/// The same engine over any canonical source, so a test can put a wrapper source
/// (T5's fault source) behind it.
fn make_ri_engine_over(
    storage: Arc<dyn Storage>,
    source: Arc<dyn CorpusContentSource>,
) -> CorpusContentEngine {
    let config = CorpusContentConfiguration::new(
        CorpusOperatingMode::Standalone,
        CorpusIndexUnitPolicy::WholeContent,
    )
    .expect("standalone whole-content configuration");
    CorpusContentEngine::open(
        storage,
        config,
        source,
        vec![EmbeddingModelConfig::RandomIndexing {
            provider: Box::new(RandomIndexingProvider::new()),
        }],
    )
    .expect("RI engine open")
}

// ── Storage inspection ─────────────────────────────────────────────────────

/// The `serving_generation` the `vector_generations` registry holds for
/// `model_id`, read from storage. `None` when the registry has no row.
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
    match rows.first()?.get("serving_generation") {
        Some(TypedValue::Int(value)) => Some(*value),
        _ => None,
    }
}

// ── Orphans ────────────────────────────────────────────────────────────────

/// Leave an orphan the way a stopped process does: begin a shadow generation
/// for `model_id` on the estate's vector store and, when asked, write one
/// `ghost` row into it. Returns the orphan's generation G, as the registry
/// allocated it. The caller drops the store and reopens the estate.
fn seed_orphan(vectors: &VectorStore, model_id: &str, ghost: bool) -> i64 {
    let allocated = vectors
        .begin_shadow_generation(&[model_id])
        .expect("begin orphan shadow");
    let generation = *allocated.get(model_id).expect("orphan generation allocated");
    if ghost {
        vectors
            .add_payload(
                GHOST_ITEM,
                1,
                &VectorPayload::from_f32(&[0.5, 0.25, 0.125, 1.0]),
                model_id,
                "v1",
                NOW_MILLIS / 1000,
            )
            .expect("write ghost row into the orphan");
    }
    generation
}

/// The state a stopped process leaves: a fresh estate, the corpus after one
/// completed reindex (the RI serving generation is 1), and an orphan for
/// `model_id`. The estate is closed when this returns, so the caller reopens it.
struct StoppedProcess {
    config: EstateConfiguration,
    source: Arc<Source>,
    orphan: i64,
    _scratch: TempDir,
}

fn stopped_process_with_orphan(model_id: &str, ghost: bool) -> StoppedProcess {
    let (config, scratch) = scratch_configuration();
    let storage = open_storage(&config);
    let source = Source::new();
    for (id, text) in CORPUS {
        source.put(id, text);
    }
    let engine = make_ri_engine(Arc::clone(&storage), &source);
    engine.reindex(NOW_MILLIS).expect("setup: first reindex");
    assert_eq!(
        serving_generation(storage.as_ref(), RI_MODEL_ID),
        Some(1),
        "setup: the first reindex publishes generation 1"
    );
    let orphan = seed_orphan(&engine.shared_vector_store(), model_id, ghost);
    drop(engine);
    drop(storage);
    StoppedProcess { config, source, orphan, _scratch: scratch }
}

/// A model no slot owns. Its orphan must survive every reindex (T3).
const FOREIGN_MODEL_ID: &str = "foreign-model-v1";

/// Generations of every `vectors` row for `item_id` under `model_id`, sorted.
/// A shadow row carries its shadow generation in the `generation` column.
fn raw_generations(storage: &dyn Storage, model_id: &str, item_id: &str) -> Vec<i64> {
    let predicate = StoragePredicate::And(vec![
        StoragePredicate::Eq(
            Column::new("vectors", "model_id"),
            TypedValue::Text(model_id.to_string()),
        ),
        StoragePredicate::Eq(
            Column::new("vectors", "item_id"),
            TypedValue::Text(item_id.to_string()),
        ),
    ]);
    let rows = storage
        .row_store()
        .query("vectors", Some(&predicate), &[], None, None)
        .expect("query vectors");
    let mut generations: Vec<i64> = rows
        .iter()
        .filter_map(|row| match row.get("generation") {
            Some(TypedValue::Int(generation)) => Some(*generation),
            _ => None,
        })
        .collect();
    generations.sort_unstable();
    generations
}

mod source;
use source::*;
mod skip_path_faults;
use skip_path_faults::*;

mod resume_and_abandon;
mod skip_path_abandon;
mod failed_reindex;

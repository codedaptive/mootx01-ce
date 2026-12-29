// Erasure phase B tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup corpus_erasure_phase_b_tests's child test modules share; one file keeps the helpers they share.
//! Standalone erasure gates for S-249, S-250, S-251 and the S-256 fence, using public APIs.
//! Composition lifecycle and additional reader gates live in `sync_engine_state_tests/`.
//!
//! Gates here: the frontier-named identity of an identical re-add (S-249), one immutable row per
//! erasure folded to the maximum with the shared-fixture check (S-250), reader visibility before
//! the limit across BM25, recall, the float nearest and farthest lanes, reopen and reindex
//! (S-251), the expunge fence and the enqueue refusal of a fenced key (S-256), and the real
//! Federation engine transport for a repeated erasure and for concurrent first erasures.
//!
//! The frontier-clock gates (the `held_frontier_*` and `transaction_frontier_scrub` modules) pin the held frontier's effect on the live
//! chunk clock, on expunge, and on the canonical transaction that admits an already-allocated chunk.
//!
//! Tests whose names start `guard_` pin supporting invariants alongside the erasure scenarios.
//!
//! Each test that ingests holds `shared_lock()`, as the other erasure suites do: ingest emits
//! metrics that the telemetry tests, which hold the lock exclusively, read through a capturing sink.

use corpus_kit::{
    erasure_uuid, hybrid_recall, BundleStore, Corpus, CorpusErasureStore, CorpusInboundSyncStorage, CorpusKitError,
    CorpusKitResult, CorpusKitSync, EmbeddingModelConfig, FloatLaneOutcome, HybridRecallConfiguration,
    InvertedIndexStore, ScoredChunk, TrainableEmbeddingBasis,
};
use corpus_kit::corpus_provider_counts_store::CorpusProviderCountsStore;
use convergence_kit::{
    fed_outbound_fence_entries, FederationRelay, FederationSyncEngine, HyperplaneFamilySpec, LocalIdentity, Relay,
    SyncEngine, SyncEventKind, SyncRecord, SyncValueMap,
};
use corpus_kit_providers::RandomIndexingProvider;
use engram_lib::Engram;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::test_support::{FaultCell, FaultingStorage};
use persistence_kit::{
    AuditLog, BackendConfiguration, BlobStore, Column, EstateConfiguration, IsolationLevel, RowStore, SchemaDeclaration,
    SchemaKitRenameOutcome, SchemaLedgerVersion, SqliteStorage, Storage, StorageError, StorageEvent, StorageObserver,
    StorageResult, StoragePredicate, StorageTransaction, TableChange, TypedValue,
};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::time::{Duration, Instant};
use substrate_types::hlc::HLC;
use synapsekit::{EmbeddingProvider, SynapseKitError, VectorStore};
use uuid::Uuid;

use crate::serial::shared_lock;

type Row = BTreeMap<String, TypedValue>;

/// A host float provider for the float-lane gates. The vector is the count of the query word
/// and the count of every other word, so a text that repeats the word points at the query, and
/// a long text with one occurrence still has a non-zero similarity to it.
struct WordVectorProvider;

impl EmbeddingProvider for WordVectorProvider {
    fn model_id(&self) -> &str {
        "phase-b-word-vector-v1"
    }

    fn model_version(&self) -> &str {
        "1.0.0"
    }

    fn embed(&self, _text: &str) -> Result<Engram, SynapseKitError> {
        Ok(Engram::ZERO)
    }

    fn embed_float(&self, text: &str) -> Result<Vec<f32>, SynapseKitError> {
        let words: Vec<&str> = text.split_whitespace().collect();
        let matching = words.iter().filter(|word| word.trim_matches('.') == WORD).count();
        Ok(vec![matching as f32, (words.len() - matching) as f32])
    }
}

const SOURCE_S: &str = "source-S";
const SOURCE_T: &str = "source-T";
const SOURCE_U: &str = "source-U";
const ZONE: &str = "zone-phase-b";

/// The chunk namespace (`chunk.rs` NAMESPACE). It does not change.
const CHUNK_NAMESPACE: &str = "d6f3a1b2-7c84-4e5f-9a0b-1c2d3e4f5061";

const TEXT_X: &str = "zebrafish archive notes kept for the record.";
const TEXT_Y: &str = "zebrafish revised archive notes for the record.";

const WORD: &str = "zebrafish";
/// Dense in the query word, so it ranks first on every lane.
const TEXT_S_DENSE: &str = "zebrafish zebrafish zebrafish zebrafish zebrafish.";

/// Long, with one query word, so it ranks after the dense text.
const TEXT_T_PADDED: &str =
    "zebrafish gardening notes with a long list of unrelated words that pad this document well past the short source.";

const T_INGEST: i64 = 1_000_000;
const T_EXPUNGE: i64 = 2_000_000;
const T_REINGEST: i64 = 3_000_000;
const T_EXPUNGE_2: i64 = 4_000_000;
const T_REINGEST_2: i64 = 5_000_000;
const T_LATER: i64 = 6_000_000;

// ── Composer ────────────────────────────────────────────────────────────────

/// A per-test scratch directory, removed when the test ends, pass or fail.
struct ScratchDir(PathBuf);

impl ScratchDir {
    fn new(tag: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("corpuskit-phase-b-{tag}-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create scratch directory");
        ScratchDir(dir)
    }

    fn database(&self) -> PathBuf {
        self.0.join("estate.sqlite3")
    }
}

impl Drop for ScratchDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A new SQLite storage instance over the estate file in `scratch`.
fn open_estate(scratch: &ScratchDir) -> Arc<dyn Storage> {
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.database().to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    Arc::new(SqliteStorage::new(config).expect("open sqlite estate"))
}

/// Source ids of every float hit across the held signals.
fn float_sources(outcomes: &[(String, FloatLaneOutcome)]) -> Vec<String> {
    outcomes
        .iter()
        .flat_map(|(_, outcome)| match outcome {
            FloatLaneOutcome::Hits(hits) => hits.iter().map(|(id, _)| id.clone()).collect::<Vec<_>>(),
            _ => Vec::new(),
        })
        .collect()
}

// ── S-256: the expunge fence and the enqueue refusal ─────────────────────────

/// A Federation engine enabled on `device`'s storage, which creates the Federation side schema.
fn enabled_engine(device: &Device, relay: &Arc<dyn Relay>) -> FederationSyncEngine {
    let mut engine = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::clone(relay));
    CorpusKitSync::enable(&mut engine, corpus_kit::CorpusSyncEngineKind::Federation,
        CorpusKitSync::manifest(ZONE), Arc::clone(&device.storage)).expect("enable the federation engine");
    engine
}

/// How many of `keys` the fence would newly fence in `table`: a key already fenced counts zero.
fn newly_fenced(device: &Device, table: &str, keys: &[Uuid]) -> usize {
    let mut fenced = 0;
    device
        .storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            fenced = fed_outbound_fence_entries(txn, table, keys)?;
            Ok(())
        })
        .expect("read the fence in a transaction");
    fenced
}

/// Every named violation of every route. A route that fails outright reports its error as one
/// violation, so one route's failure never hides another's.
fn collect_routes(routes: Vec<Result<Vec<String>, String>>) -> Vec<String> {
    routes.into_iter().flat_map(|route| route.unwrap_or_else(|error| vec![error])).collect()
}

/// Source ids of a BM25 result, in rank order.
fn sources(hits: &[(String, f32)]) -> Vec<String> {
    hits.iter().map(|(source, _)| source.clone()).collect()
}

const TEXT_QUERY: &str = "zebrafish archive";

/// A source-only key that omits the fact stamp and must be refused under S-250.
const KEY_SOURCE_ONLY_S: &str = "95429CD6-EEF6-BB52-51ED-2FC3F9B7EDC9";

/// The frontier of a chunk vector.
fn vector_frontier(vector: &serde_json::Value) -> HLC {
    let frontier = &vector["frontier"];
    HLC {
        physical_time: vector_int(frontier, "physical_time"),
        logical_count: i32::try_from(vector_int(frontier, "logical_count")).expect("logical_count fits i32"),
        node_id: i32::try_from(vector_int(frontier, "node_id")).expect("node_id fits i32"),
    }
}

/// One push from `from`, then one pull on `to`.
fn sync(from: &mut Peer, to: &mut Peer) {
    from.engine.push().expect("push");
    CorpusKitSync::pull(&mut to.engine, &to.device.corpus).expect("pull");
}

/// The erasure fact A holds for `source_id`, as the sync record the outbox carries: the same key,
/// stamp and values as the row.
fn erasure_record_of(device: &Device, source_id: &str) -> SyncRecord {
    let row = device.erasure_rows(source_id).into_iter().next().expect("the device holds the erasure");
    let key = row_id(&row);
    let stamp = stamp_of(&row);
    SyncRecord::new(
        "corpus_erasures",
        SyncEventKind::Insert,
        key,
        Some(SyncValueMap::from_typed(row)),
        stamp,
        2,
        "CorpusKit",
    )
}

/// The covered flood: forty chunks of one source that all match the query, so they fill any
/// candidate pool of up to forty above a valid unaffected chunk.
fn covered_flood_items() -> Vec<(String, String, i64)> {
    (0..40).map(|n| (format!("zebrafish zebrafish covered note {n}."), SOURCE_S.to_string(), T_INGEST)).collect()
}

/// The substrate handles a direct `hybrid_recall::recall` takes, built over the estate storage
/// the way the module's own tests build them.
struct DirectHandles {
    vector: Arc<VectorStore>,
    bundle: BundleStore,
    inverted: Arc<InvertedIndexStore>,
}

fn direct_handles(storage: &Arc<dyn Storage>, corpus: &Corpus) -> DirectHandles {
    DirectHandles {
        vector: corpus.shared_vector_store(),
        bundle: BundleStore::open(Arc::clone(storage)).expect("open the bundle store"),
        inverted: InvertedIndexStore::open_for_storage(storage).expect("open the inverted index"),
    }
}

/// One direct `hybrid_recall::recall` for `WORD`, over handles built by the caller.
fn direct_recall_with(corpus: &Corpus, handles: &DirectHandles, limit: usize) -> CorpusKitResult<Vec<ScoredChunk>> {
    let probe = corpus.embed(WORD).expect("embed the query");
    hybrid_recall::recall(
        &probe,
        WORD,
        corpus.model_id(),
        limit,
        &handles.vector,
        &handles.inverted,
        &handles.bundle,
        HybridRecallConfiguration::default(),
    )
}

mod device;
mod row_helpers;
mod federation_peers;
mod shared_corpus;
mod armed_frontier_storage;
use device::*;
use row_helpers::*;
use federation_peers::*;
use shared_corpus::*;
use armed_frontier_storage::*;
mod held_frontier_fixtures;
use held_frontier_fixtures::*;
mod frontier_scrub_fixtures;
use frontier_scrub_fixtures::*;

mod readd_identity;
mod immutable_erasure_rows;
mod covered_hits;
mod prelimit_readers;
mod expunge_fence;
mod transport_repeated_erasure;
mod import_paths;
mod transport_late_chunk;
mod fence_rollback;
mod held_frontier_allocations;
mod held_frontier_expunge_clock;
mod transaction_frontier_scrub;

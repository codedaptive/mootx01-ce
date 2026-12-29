// Sync engine state tests, one subject per child module (declared at the end of this file).
// Past 150 lines: the header and the setup sync_engine_state_tests's child test modules share; one file keeps the helpers they share.
//! Composition state for the corpus sync engines (S-259, the S-256
//! fence, S-251 reconcile and fail-closed reads). The gates use the composition's durable
//! engine-initialization state through `CorpusSyncEngineKind`,
//! `CorpusSyncEngineInitializationState`, `CorpusSyncEngineStateStore`, `CorpusKitSync::enable`
//! and `Corpus::reconcile_erasure_derived_state`, and on the keyword reader's fallible
//! `Corpus::bm25_top_k_by_source` surface. The Federation gates drive the real public Federation
//! engine. The probe and observed engines are test doubles; each states its caller precondition.

use corpus_kit::{
    erasure_uuid, hybrid_recall, BundleStore, Chunk, Corpus, CorpusErasureStore, CorpusInboundSyncStorage,
    CorpusKitError, CorpusKitResult, CorpusKitSync, CorpusSyncEngineInitializationState, CorpusSyncEngineKind,
    CorpusSyncEngineStateStore, EmbeddingModelConfig, FloatLaneOutcome, HybridRecallConfiguration, InvertedIndexStore,
    ScoredChunk,
};
use convergence_kit::{
    fed_outbound_fence_entries, ConflictPolicy, FederationRelay, FederationSyncEngine, HyperplaneFamilySpec,
    LocalIdentity, Relay, SyncDirection, SyncEngine, SyncError, SyncEvent, SyncEventKind, SyncManifest, SyncReceipt,
    SyncRecord, SyncResult, SyncState, SyncValueMap, SyncedTable,
};
use persistence_kit::{
    AuditLog, BlobStore, Column, EstateConfiguration, IsolationLevel, OrderClause, RowHandle,
    RowStore, SchemaDeclaration, SchemaKitRenameOutcome, SchemaLedgerVersion, Storage,
    StorageError, StorageObserver, StoragePredicate, StorageResult, StorageRow, StorageTransaction, TypedValue,
};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};
use substrate_types::hlc::HLC;
use synapsekit::VectorStore;
use uuid::Uuid;

use crate::serial::shared_lock;

const SOURCE_T: &str = "source-T";
const ZONE: &str = "zone-state";

const TEXT_T: &str = "zebrafish gardening notes with a long list of unrelated words that pad this document.";
const QUERY: &str = "zebrafish";

fn federation_state(storage: &Arc<dyn Storage>) -> Option<CorpusSyncEngineInitializationState> {
    CorpusSyncEngineStateStore::open_for_storage(storage)
        .expect("open the engine state store")
        .state(CorpusSyncEngineKind::Federation)
        .expect("read the engine state")
}

fn federation_engine() -> FederationSyncEngine {
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay)
}

/// How many of `keys` the fence would newly fence in `table`: a key already fenced counts zero.
fn newly_fenced(storage: &Arc<dyn Storage>, table: &str, keys: &[Uuid]) -> usize {
    let mut fenced = 0;
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            fenced = fed_outbound_fence_entries(txn, table, keys)?;
            Ok(())
        })
        .expect("read the fence in a transaction");
    fenced
}

/// A test double implementing `SyncEngine`; it is not a transport. Caller precondition: the test
/// passes it to `CorpusKitSync::enable` as the engine, so the composition's enable is the verb whose
/// ordering is observed. Its `enable` records the composition state it reads, and it refuses the
/// enable when `refuse` is set. Its other verbs are no-ops and report `Disabled`.
struct ProbeEngine {
    seen_during_enable: Arc<Mutex<Option<CorpusSyncEngineInitializationState>>>,
    refuse: bool,
}

impl SyncEngine for ProbeEngine {
    fn enable(&mut self, _manifest: SyncManifest, storage: Arc<dyn Storage>) -> SyncResult<()> {
        let state = CorpusSyncEngineStateStore::open_for_storage(&storage)
            .expect("open the engine state store during enable")
            .state(CorpusSyncEngineKind::Federation)
            .expect("read the composition state during enable");
        *self.seen_during_enable.lock().expect("probe lock") = state;
        if self.refuse {
            return Err(SyncError::TransportFailure { detail: "probe refuses enable".into() });
        }
        Ok(())
    }

    fn disable(&mut self) -> SyncResult<()> {
        Ok(())
    }

    fn push(&mut self) -> SyncResult<SyncReceipt> {
        Ok(SyncReceipt { pushed: 0, pulled: 0, conflicts: 0, timestamp_secs: 0 })
    }

    fn pull(&mut self) -> SyncResult<SyncReceipt> {
        Ok(SyncReceipt { pushed: 0, pulled: 0, conflicts: 0, timestamp_secs: 0 })
    }

    fn subscribe(&mut self) -> Receiver<SyncEvent> {
        std::sync::mpsc::channel().1
    }

    fn state(&self) -> SyncState {
        SyncState::Disabled
    }
}

// ── Lifecycle gates: finalization failure and pending skew ───────────────────

const ERASURE_TABLE: &str = "corpus_erasures";
const STATE_TABLE: &str = "corpus_sync_engine_state";
const SKEW_TABLE: &str = "_fed_pending_skew";

/// The CorpusKit manifest at schema version 3: the version a sender speaks ahead of the receiver.
fn future_manifest() -> SyncManifest {
    SyncManifest::new(
        "CorpusKit",
        3,
        ZONE,
        vec![
            SyncedTable::new("chunks", "id")
                .with_direction(SyncDirection::Bidirectional)
                .with_conflict_policy(ConflictPolicy::AppendOnly),
            SyncedTable::new(ERASURE_TABLE, "id")
                .with_direction(SyncDirection::Bidirectional)
                .with_conflict_policy(ConflictPolicy::AppendOnly),
        ],
    )
}

/// The number of entries held in the pending-skew queue, read on the raw storage.
fn held_skew_count(storage: &Arc<dyn Storage>) -> usize {
    storage.row_store().count(SKEW_TABLE, None).expect("count the pending-skew queue")
}

const SOURCE_U: &str = "source-U";
const TEXT_LIVE: &str = "zebrafish live note added after the cleanup.";

const T_LATER: i64 = 4_000_000;

fn float_hit_sources(outcomes: Vec<(String, FloatLaneOutcome)>) -> Vec<String> {
    outcomes
        .into_iter()
        .flat_map(|(_, outcome)| match outcome {
            FloatLaneOutcome::Hits(hits) => hits.into_iter().map(|(id, _)| id).collect::<Vec<_>>(),
            _ => Vec::new(),
        })
        .collect()
}

/// Every source a reader returns for the query: BM25, recall, and both float lanes.
fn readable_sources(corpus: &Corpus) -> Vec<String> {
    let mut sources: Vec<String> =
        corpus.bm25_top_k_by_source(QUERY, 10).expect("keyword recall").into_iter().map(|(source, _)| source).collect();
    sources.extend(corpus.recall(QUERY, 10, T_INGEST).expect("recall").into_iter().map(|hit| hit.chunk.source_id));
    sources.extend(float_hit_sources(corpus.float_nearest_per_signal(QUERY, 10)));
    sources.extend(float_hit_sources(corpus.float_farthest_per_signal(QUERY, 10)));
    sources
}

/// The live ids of `source_id`'s chunks, read on the raw storage: a scrubbed row holds "" and is
/// left out.
fn texted_chunk_ids(storage: &Arc<dyn Storage>, source_id: &str) -> Vec<Uuid> {
    let predicate = StoragePredicate::Eq(Column::new("chunks", "source_id"), TypedValue::Text(source_id.into()));
    storage
        .row_store()
        .query("chunks", Some(&predicate), &[], None, None)
        .expect("read chunk rows")
        .into_iter()
        .filter(|row| matches!(row.values.get("text"), Some(TypedValue::Text(text)) if !text.is_empty()))
        .filter_map(|row| match row.values.get("id") {
            Some(TypedValue::Uuid(id)) => Some(*id),
            _ => None,
        })
        .collect()
}

/// The chunk ids the recall reader returns for the query: the chunk-level view that tells old S and
/// newer S apart, which the source-level keyword reader does not.
fn recall_ids(corpus: &Corpus) -> Vec<Uuid> {
    corpus.recall(QUERY, 10, T_INGEST).expect("recall").into_iter().map(|hit| hit.chunk.id).collect()
}

// ── Guarded chunk writes: the seam reads the lifecycle inside the write's transaction ──

/// The chunks table, as the seam's rules write it.
const CHUNK_TABLE: &str = "chunks";

// ── Pending-skew retirement: exact-key batching and transactional rollback ──

const OUTBOX_TABLE: &str = "_fed_outbox";
const FENCE_TABLE: &str = "_fed_outbound_fence";

/// A held HLC below the erasure stamp, and one far above what the local mint reaches.
const HELD_LOW: HLC = HLC { physical_time: 100, logical_count: 0, node_id: 1 };
const HELD_HIGH: HLC = HLC { physical_time: 5_000_000_000, logical_count: 0, node_id: 1 };

/// The bind count of a predicate: one per equality and one per `In` member, summed through `And`.
/// The deletes these tests observe bind only `And`, `Eq` and `In`.
fn predicate_bindings(predicate: &StoragePredicate) -> usize {
    match predicate {
        StoragePredicate::And(parts) => parts.iter().map(predicate_bindings).sum(),
        StoragePredicate::In(_, values) => values.len(),
        StoragePredicate::Eq(_, _) => 1,
        _ => 0,
    }
}

/// Every held (table, row key) pair in the pending-skew queue, as stored, read through `rows`.
fn held_pairs(rows: &dyn RowStore) -> BTreeSet<(String, String)> {
    rows.query(SKEW_TABLE, None, &[], None, None)
        .expect("read the pending-skew queue")
        .into_iter()
        .filter_map(|row| match (row.values.get("table_name"), row.values.get("row_key")) {
            (Some(TypedValue::Text(table)), Some(TypedValue::Text(key))) => Some((table.clone(), key.clone())),
            _ => None,
        })
        .collect()
}

/// The queued outbound changes in `_fed_outbox`.
fn outbox_count(storage: &Arc<dyn Storage>) -> usize {
    storage.row_store().count(OUTBOX_TABLE, None).expect("count the outbox")
}

/// The outbound fences held for `table`.
fn fence_count(storage: &Arc<dyn Storage>, table: &str) -> usize {
    let predicate = StoragePredicate::Eq(Column::new(FENCE_TABLE, "table_name"), TypedValue::Text(table.to_string()));
    storage.row_store().count(FENCE_TABLE, Some(&predicate)).expect("count the outbound fences")
}

/// A record `table` row `key` as a peer sends it at `schema_version`, for the receiver's queue.
fn held_record(table: &str, key: Uuid, source_id: &str, hlc: HLC, schema_version: i32) -> SyncRecord {
    let values = BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(key)),
        ("source_id".to_string(), TypedValue::Text(source_id.to_string())),
    ]);
    SyncRecord::new(table, SyncEventKind::Insert, key, Some(SyncValueMap::from_typed(values)), hlc, schema_version, "CorpusKit")
}

/// Queue `records` on the peer, push them, and pull them into the receiver's queue.
fn deliver(peer: &mut FederationSyncEngine, receiver: &mut FederationSyncEngine, records: Vec<SyncRecord>) {
    for record in records {
        peer.enqueue(record).expect("the peer queues the record");
    }
    peer.push().expect("the peer pushes");
    receiver.pull().expect("the receiver pulls");
}

/// A schema-2 receiver enabled through the composition on `storage`, and a schema-3 peer on
/// `peer_storage` paired with it. Both share one relay, so the peer's pushes reach the receiver's pulls.
fn composition_receiver_and_peer(
    storage: &Arc<dyn Storage>,
    peer_storage: &Arc<dyn Storage>,
) -> (FederationSyncEngine, FederationSyncEngine) {
    let relay: Arc<dyn Relay> = Arc::new(FederationRelay::new());
    let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), Arc::clone(&relay));
    CorpusKitSync::enable(&mut receiver, CorpusSyncEngineKind::Federation, CorpusKitSync::manifest(ZONE), Arc::clone(storage))
        .expect("enable the schema-2 receiver through the composition");
    let mut peer = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
    peer.enable(future_manifest(), Arc::clone(peer_storage)).expect("enable the schema-3 peer");
    peer.pair(&receiver, HyperplaneFamilySpec::new(7)).expect("the peer pairs with the receiver");
    receiver.pair(&peer, HyperplaneFamilySpec::new(7)).expect("the receiver pairs with the peer");
    (receiver, peer)
}

mod fixtures;
mod faulting_writes;
mod chunk_write_spies;
use fixtures::*;
use faulting_writes::*;
use chunk_write_spies::*;
mod state_fixtures;
use state_fixtures::*;

mod composition_intent;
mod keyword_read_faults;
mod lifecycle_gates;
mod reopen_and_cleanup;
mod training;
mod frontier_vectors;
mod composition_pull;
mod guarded_chunk_writes;
mod skew_retirement;
mod skew_rollback;

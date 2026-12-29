// corpus_struct.rs: `Corpus`, the unified RAG entry point (the struct; its methods are in the sibling files).

use super::*;

/// Unified RAG entry point for corpus-kit.
///
/// Composes `BundleStore`, `InvertedIndexStore` (SQLite-backed BM25),
/// `VectorStore`, and an `EmbeddingProvider` internally. No SynapseKit type
/// appears in any public method signature.
///
/// Lifecycle: construct via `Corpus::open`, then call `ingest` to add
/// documents and `recall` to query. `BundleStore` is append-only, so
/// `remove` clears the recall index without deleting content rows.
///
/// `chunk_source_map` is an in-memory reverse map from chunk UUID to
/// source_id (drawer ID). It is warm-loaded on open by `BundleStore::chunk_source_pairs`,
/// which reads full chunk rows (text included) and keeps only `id` and `source_id`.
/// It is maintained in lockstep with InvertedIndexStore during ingest and remove. This allows
/// `bm25_top_k_by_source` to aggregate chunk-level BM25 scores to source
/// (drawer) level without a secondary storage query.
pub struct Corpus {
    /// The estate's backing storage, retained so the ingest queue can choose a
    /// durable on-disk maildir backend when the estate is file-backed (SQLite)
    /// versus a transient in-memory queue when the estate is in-memory. See
    /// `mount_ingest_queue`. `pub(crate)` so the `corpus_ingest_queue` module can
    /// read the backend kind.
    pub(crate) storage: Arc<dyn Storage>,
    pub(super) bundle_store: BundleStore,
    pub(super) estate_clocks: Arc<EstateClocks>,
    pub(crate) inverted_index: Arc<InvertedIndexStore>,
    pub(crate) rebuild_duty: Mutex<Option<Arc<crate::bm25_rebuild_duty::BM25RebuildDuty>>>,
    /// In-memory reverse map: chunk UUID → source_id (drawer ID).
    /// Warm-loaded on every open by `BundleStore::chunk_source_pairs`, which reads
    /// full chunk rows (text included) and keeps only `id` and `source_id`.
    /// Maintained in lockstep with InvertedIndexStore during ingest and remove.
    pub(super) chunk_source_map: Mutex<std::collections::HashMap<uuid::Uuid, String>>,
    /// The estate's single dense vector store, held behind `Arc` so the
    /// composition layer (GeniusLocusKit) can BORROW this exact instance for its
    /// scored-recall vector lane via `shared_vector_store()` rather than
    /// constructing a second `VectorStore` over the same `vectors` table. One
    /// store, one resident array, one on-disk sidecar kept in sync by every write.
    pub(super) vector_store: Arc<VectorStore>,
    pub(super) basis_store: BasisStore,
    /// Persisted, incrementally-maintained per-provider statistics (the counts table).
    /// Durable home for each trainable provider's additive state, grown on write
    /// and read on refactor.
    pub(super) counts_store: CorpusProviderCountsStore,
    /// Records which source ids are removed (recall-suppressed). The chunks table is
    /// append-only, so `remove` cannot delete chunk rows; this lets every rebuild
    /// path (reindex, BM25-rebuild-on-open, first-ingest train, count) exclude
    /// removed sources so they cannot resurface. Re-ingest clears the row
    /// (reactivation).
    pub(super) removed_source_store: RemovedSourceStore,
    /// The ordered per-provider slots, one per held `EmbeddingModelConfig`, in
    /// construction order. `slots[0]` is the DEFAULT signal that the single-signal
    /// entry points (`recall`, `float_nearest`, `embed`, `embed_float`, `model_id`,
    /// `supports_float`) delegate to. Never empty: every constructor builds at
    /// least one slot. For N=1 this holds exactly one slot and every fan-out loop
    /// runs once. Each slot owns its handle Mutex, fresh-basis blob, and cached
    /// modelID; the VectorStore/BasisStore, already keyed by (model_id,
    /// model_version), hold the N providers' rows side by side with no schema change.
    pub(super) slots: Vec<ProviderSlot>,
    /// The Corpus-owned ingest queue + drain worker pool. `None` until
    /// `mount_ingest_queue`. Behind a Mutex because both `&self` enqueue/drain
    /// and the background drain thread touch it. See `corpus_ingest_queue/ingest_queue_state.rs`.
    pub(crate) ingest_queue: Mutex<Option<IngestQueueState>>,
    /// When installed, invoked after batch processing and before terminal replies,
    /// with every decodable job's source ID, including empty or refused jobs, and
    /// the pass's encode-end instant from `drain_clock`.
    /// GeniusLocusKit can use it to coordinate room rollup without CorpusKit
    /// reaching into LocusKit. Batches with no decodable jobs skip the callback.
    pub(crate) on_encoded: Mutex<Option<OnEncoded>>,
    /// The drain clock: read once per drain pass, after the batch ingest, for
    /// the on-encoded instant only (S-521).
    pub(crate) drain_clock: DrainClock,
    pub(crate) claim_gate: Option<Arc<dyn queuekit::QueueClaimGate>>,
    /// Queued writes the drain refused permanently (`CorpusKitError::is_permanent_refusal`),
    /// keyed by source id with the refusal. Such a job is replied `Blocked` once and never
    /// retried; this map is the caller's read of why (`ingest_refused_content`). An entry
    /// leaves the map when a later ingest of the same source succeeds.
    pub(crate) refused_ingest: Mutex<BTreeMap<String, CorpusKitError>>,
    /// The encode drain's SPEED (user/AI-declared via the import `mode`).
    /// Foreground embeds across all cores; background caps to ~a quarter (see
    /// `embed_concurrency_cap`) so a very large import leaves the machine
    /// headroom. SPEED axis only — write strategy is size-gated, not set here.
    /// Behind a Mutex for `&self` interior mutation via `set_encode_speed`.
    pub(crate) encode_speed: Mutex<EncodeSpeed>,
    /// Test-only ingest failure hook (exercises the at-least-once retry path).
    /// `None` in production. Gated like `forced_float_error`, so production builds
    /// carry no knowledge of it.
    #[cfg(any(test, feature = "test-seams"))]
    pub(crate) ingest_failure_hook: Mutex<Option<IngestFailureHook>>,
    /// Test-only seam: when `Some`, `float_nearest` returns `StoreError(this)` on the
    /// next call, consuming the value. Never set in production code.
    ///
    /// Available only under the `test-seams` feature, which crates enable in
    /// `[dev-dependencies]` when they need force-testing. Production builds carry
    /// no knowledge of this field.
    #[cfg(any(test, feature = "test-seams"))]
    pub forced_float_error: Mutex<Option<String>>,
    /// Training path decisions recorded per modelID on the last
    /// `reindex` pass. Reset at the start of each pass. External tests
    /// read this via `training_path_decisions()` to assert the BRANCH taken,
    /// not only the basis digest.
    pub(super) training_path_decisions: Mutex<BTreeMap<String, TrainingPathDecision>>,
}

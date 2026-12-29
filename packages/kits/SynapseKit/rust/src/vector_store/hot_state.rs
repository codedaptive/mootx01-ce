// Over 150 lines: one struct body (HotState, 322 lines of fields and their docs); splitting it would change logic.
//! `HotState`: the hot-path state behind `VectorStore::state`.

use super::*;

// ── Hot-path inner state ──────────────────────────────────────────────────

/// Mutable hot-path state, protected by a Mutex.
///
/// Separate from the immutable `Storage` reference so that read-heavy
/// `find_nearest` can lock only the index state (not the storage handle).
pub(super) struct HotState {
    /// Committed rows must be recovered before publication can finish.
    pub(super) publication_owed: bool,
    /// Models named by owed work; None means unknown scope and drops all lanes.
    /// Unknown debt dominates later scoped marks until recovery succeeds.
    pub(super) publication_owed_models: Option<BTreeSet<String>>,
    /// Both edges of every durable mutation move the revision. Open mutations
    /// prevent a recovery from installing between a write and its resident mirror.
    pub(super) store_revision: u64,
    pub(super) mutations_open: usize,
    /// The receiver, inbox and retained queue are drained only under the state lock.
    /// Recovery retains the queue for replay and uses its addresses to scope lane drops.
    pub(super) commit_receiver: Option<Receiver<TableChange>>,
    /// Receipts removed from the receiver but not yet observed. The worker's
    /// check leaves shadow byte credits, positions, HNSW membership epochs and
    /// store_revision unchanged because a boundary may be open.
    pub(super) commit_inbox: std::collections::VecDeque<TableChange>,
    pub(super) commit_queue: std::collections::VecDeque<TableChange>,
    /// Prefix already represented by the last installed full committed snapshot.
    /// Recovery resolves its changed models before advancing this boundary.
    /// A key-only delete absent from that snapshot is an idempotent no-op.
    pub(super) snapshot_commit_prefix: usize,
    pub(super) commit_error: Option<SynapseKitError>,
    #[cfg(any(test, feature = "test-support"))]
    pub(super) commit_worker_entry_hold: Option<Arc<dyn Fn() + Send + Sync>>,
    #[cfg(any(test, feature = "test-support"))]
    pub(super) commit_worker_admission_probe: Option<Arc<dyn Fn(bool) + Send + Sync>>,
    #[cfg(any(test, feature = "test-support"))]
    pub(super) commit_worker_tick_probe: Option<Arc<dyn Fn() + Send + Sync>>,
    /// SQLite deletes carry only the UUID; retain its logical address so a late
    /// delete can be applied without trusting an earlier insert's payload.
    pub(super) commit_positions: std::collections::HashMap<Uuid, (VectorExactKey, i64)>,
    /// True once `commit_positions` holds the address of every row the inventory read found.
    pub(super) commit_inventory_taken: bool,

    /// Sidecar-backed persistent store. Present when the caller supplies
    /// a sidecar path at construction. When `None`, the resident array is
    /// held purely in memory (rebuilt from the table on first use).
    pub(super) array_store: Option<ResidentArrayStore>,

    /// Binary brute-force index — the conformance oracle.
    ///
    /// Always kept in sync with the resident array. Used directly when
    /// `live_binary_count < mih_threshold`, and as the backing array
    /// source for key iteration in all delete paths.
    pub(super) brute_force_index: BruteForceIndex,

    /// Multi-Index Hashing index — sub-linear EXACT Hamming KNN.
    ///
    /// Always kept in sync with `brute_force_index`. Active when
    /// `live_binary_count >= mih_threshold`.
    pub(super) mih_index: MIHIndex,

    /// Registry stamp the resident binary pair was built from. Kept with the
    /// pair so a cache refresh cannot change the generation reported by its hits.
    pub(super) binary_pair_generations: GenerationStamp,

    /// Count of live (non-tombstoned) binary vectors.
    ///
    /// Incremented on successful insert (non-replacement), decremented on
    /// delete. Drives the threshold policy in `select_index`.
    pub(super) live_binary_count: u32,

    /// Below this count use BruteForce; at or above, use MIH.
    ///
    /// Set at construction; overridable via `new_with_threshold`.
    pub(super) mih_threshold: u32,

    /// True when MIH is the active (hot) index; false when BruteForce is.
    ///
    /// Updated by `select_index`. Separate from `live_binary_count >= mih_threshold`
    /// to avoid recomputing the condition in hot paths.
    pub(super) is_mih_active: bool,

    /// True once both indexes have been populated. Set by `ensure_index_built_locked`
    /// on the first `find_nearest` or write call.
    pub(super) index_built: bool,

    /// Deferred-index (bulk-write) mode.
    /// While active, `add_payloads` appends to the durable table + resident array
    /// but DEFERS the MIH + brute-force rebuild; `publish_resident_index` rebuilds
    /// once at the end of the burst (O(N) bulk import instead of O(N²) per-write).
    pub(super) deferred_index_active: bool,

    /// At least one deferred append since the last publish. An idle barrier is
    /// a no-op only when no publication is owed and no notification needs installing.
    pub(super) deferred_index_dirty: bool,

    /// Live full keys grouped by the durable schema's logical UNIQUE position.
    /// The grouping excludes model version, so a version bump removes the stale
    /// resident slot instead of leaving two searchable versions in memory.
    pub(super) deferred_live_keys: Option<
        std::collections::HashMap<
            VectorExactKey,
            std::collections::HashSet<VectorRecordKey>,
        >,
    >,

    /// Full keys superseded in the active window. Small-delta publication uses
    /// these to remove stale model-version entries before incremental upsert.
    pub(super) deferred_replaced_keys: std::collections::HashSet<VectorRecordKey>,

    /// Memory-only deferral buffer.
    /// With no sidecar `array_store`, deferred `add_payloads` records accumulate
    /// here and `publish_resident_index` merges them all in one pass at burst end.
    pub(super) deferred_pending_records: Vec<(VectorRecordKey, Vec<u8>)>,

    /// Number of small incremental publications since the last full snapshot
    /// materialization. Bounds tombstone history in the brute-force oracle.
    pub(super) incremental_publication_count: usize,

    /// Maximum records allowed in `deferred_pending_records` before an
    /// intermediate flush is forced (memory-only deferred path only).
    /// Default is `DEFERRED_PENDING_LIMIT` (50_000). Configurable via
    /// `new_with_deferred_limit` so tests can use a small value to exercise
    /// the back-pressure flush path without large record counts.
    pub(super) deferred_pending_limit: usize,

    /// The in-house exact float indices, ONE PER modelID, over the float32 rows in
    /// the `vectors` table. Floats live in resident float arrays scanned by
    /// `FloatBruteForceIndex` — no external engine.
    ///
    /// ## Why per-modelID
    ///
    /// `FloatBruteForceIndex` requires a SINGLE stride (one dimension) per index
    /// and `search` errors when the probe dimension does not match the array
    /// stride. Different models emit different float dimensions, and an
    /// N-provider corpus holds several models' float rows in one `vectors`
    /// table, so a SINGLE shared index built from the first record's stride
    /// would be corrupt for every other model and error on query. Spec I-4 keeps
    /// models on disjoint partitions and forbids cross-model comparison, so the
    /// correct structure is one index per modelID, built from that model's rows
    /// only (uniform stride). For a single-model corpus the map holds exactly
    /// one entry.
    ///
    /// The float lane is reproducible-within-config, NOT four-way bit-identical
    /// (SPEC B-13), so it is kept on its own indices, separate from the
    /// binary `brute_force_index`/`mih_index` (I-7). Built lazily per modelID on
    /// the first `find_nearest_float` for that model; the entry's presence in
    /// the map is the per-model "built" flag.
    ///
    /// The map owns each index's charge on the process-wide
    /// `ResidentMemoryLedger` (PERSISTENCEKIT_SPEC I-22a): every way an index
    /// leaves it (`remove`, `clear`, the store's drop) credits the charge back.
    pub(super) float_indices: ResidentFloatIndices,

    /// Generation fetched by each resident exact index, set with its install.
    /// Entries without a resident index are ignored; every install overwrites it.
    pub(super) float_index_generations: HashMap<String, i64>,

    /// Per-modelID approximate nearest-neighbour graphs (HNSW).
    ///
    /// Activates at/above `VectorStore.hnsw_threshold` live vectors per modelID.
    /// Loaded from the `hnsw_graph` SQLite table on first qualifying
    /// `find_nearest_float` call (persisted by a rebuild and BETA compact).
    pub(super) hnsw_indices: std::collections::HashMap<String, HNSWIndex>,

    /// Live float32 vector count per modelID. Used to decide when to activate
    /// HNSW above the crossover threshold.
    ///
    /// Set when `ensure_float_index_built_locked` builds the per-model float index,
    /// and incremented by `add_payload` when a mirrored float32 write adds a new
    /// position (a replacement leaves it unchanged). Every path that drops the
    /// model's float index drops this count with it.
    pub(super) live_float_counts: std::collections::HashMap<String, u32>,

    /// Number of times the HNSW graph was REBUILT (not loaded) per modelID.
    ///
    /// Incremented by each rebuild attempt that installs a graph after a full
    /// corpus re-insert (`rebuild_hnsw_index_attempt`, run once by
    /// `rebuild_hnsw_index` and up to three times by
    /// `publish_shadow_generation`); an attempt the install guard abandons
    /// does not count. A LOAD from the `hnsw_graph` table does NOT increment
    /// this counter.
    /// Exposed for test assertions so tests can distinguish process-restart
    /// load paths (build_count == 0) from inline builds (build_count > 0).
    pub(crate) hnsw_build_count: std::collections::HashMap<String, u32>,

    /// ModelID partitions grown by write mirrors or reconciled loads since `flush()`.
    ///
    /// `add_payload` sets this when it mirrors a float32 insert into an active
    /// HNSW graph; a reconciled load sets it after installing a graph with new
    /// members. `flush()` drains the set and calls `persist_hnsw_graph` for each
    /// dirty partition before flushing the binary sidecar.
    pub(super) hnsw_graph_dirty: std::collections::HashSet<String>,

    /// Number of times the sidecar was detected as stale and rebuilt from
    /// the `vectors` table in the lifetime of this `VectorStore` instance.
    ///
    /// Incremented by `ensure_index_built_locked` on each stale-sidecar path.
    /// Zero means the sidecar was current on load (the normal path). Exposed
    /// for test assertions only — callers should not use this value to drive
    /// application logic.
    pub(super) sidecar_rebuild_count: usize,

    // ── Shadow-swap in-memory caches (SPEC B-16 to B-16d) ──

    /// Serving generation per modelID, cached from `vector_generations`.
    /// Empty on open: an absent entry means the registry has not been read for
    /// that model yet, not that it serves generation 0. Readers that need the
    /// value go through `generation_routing_locked`, `serving_generation()` or
    /// an index build, each of which reads the registry on a miss (a model with
    /// no registry row serves generation 0).
    ///
    /// Written by `generation_routing_locked` (loads all three registry caches
    /// and records the model in `registry_loaded`), `serving_gen_predicate_core`
    /// (every model with a registry row, on an index build),
    /// `serving_generation()` (on a miss), `begin_shadow_generation` and
    /// `publish_shadow_generation` (after the flip commits). A read that a
    /// publish flip overlapped fills nothing (see `registry_flips_open`).
    pub(crate) serving_generations: std::collections::HashMap<String, i64>,

    /// Shadow generation per modelID while a shadow is 'building'.
    /// For a model in `registry_loaded`, an absent entry means no building
    /// shadow; for any other model it means the registry has not been read yet.
    ///
    /// Written by `generation_routing_locked` (loads all three registry caches
    /// and records the model in `registry_loaded`), `shadow_generation()` (on a
    /// miss), `begin_shadow_generation` (inserts), and
    /// `publish_shadow_generation` and `abandon_shadow_generation` (remove).
    pub(crate) shadow_generations: std::collections::HashMap<String, i64>,

    /// Shadow state string per modelID.
    ///   'building'        — shadow in flight, incomplete.
    ///   'pending-reclaim' — flip committed, superseded rows not yet deleted.
    ///   'abandoned'       — last abandoned shadow number retained in the registry.
    /// For a model in `registry_loaded`, an absent entry means no cached shadow
    /// state; abandon removes this entry while retaining 'abandoned' on disk.
    /// For any other model it means the registry has not been read yet.
    ///
    /// Written by the same paths as `shadow_generations`: loaded by
    /// `generation_routing_locked` and `shadow_generation()`, set by begin and
    /// publish, removed by abandon and by reclaim (when it clears
    /// 'pending-reclaim').
    pub(crate) shadow_states: std::collections::HashMap<String, String>,

    /// Models whose `vector_generations` row has been read into all three
    /// registry caches above by `generation_routing_locked`. Empty on open.
    ///
    /// A cached `serving_generations` entry alone does not show this:
    /// `serving_gen_predicate_core` and `serving_generation()` fill only that
    /// map, leaving `shadow_generations` and `shadow_states` unread. Once a
    /// model is in this set, every registry writer in this type keeps routing
    /// consistent with the row it writes; `shadow_states` may omit 'abandoned'.
    pub(crate) registry_loaded: std::collections::HashSet<String>,

    /// Number of `publish_shadow_generation` flips whose storage transaction
    /// is open right now.
    ///
    /// On SQLite every handle shares one connection, so a registry read made
    /// while a flip's transaction is open (from another thread) sees the
    /// uncommitted flip. Such a read may answer the call that made it, but it
    /// must not be cached: if the flip rolls back, a cached value would keep
    /// serving a generation that never committed. Every registry cache fill,
    /// and every float index and HNSW graph built from a registry read, checks
    /// that no flip overlapped its read first. Raised and lowered only by
    /// `RegistryFlipWindow`.
    pub(crate) registry_flips_open: u32,

    /// Bumped when a flip's transaction opens and again when it closes,
    /// committed or rolled back. A read that sees the same epoch before and
    /// after, with no flip open, overlapped no flip.
    pub(crate) registry_flip_epoch: u64,

    /// Per-model HNSW membership epoch: the install guard of SPEC B-13h.
    ///
    /// Bumped, under the same lock section as the change, by every serving
    /// float32 write of the model (before its HNSW mirror) and every drop of
    /// the model's resident graph after a durable mutation of its rows. A
    /// rebuild or load stamps it before its table read; a stamp that no
    /// longer matches at the install means a write or delete landed in
    /// between, so the graph built from the read is neither installed nor
    /// persisted. A swap retries its abandoned rebuild first, three attempts
    /// in all (SPEC B-13h, `SWAP_HNSW_REBUILD_ATTEMPTS`); after any other
    /// abandon, or a swap's third, the next qualifying query loads.
    pub(super) hnsw_membership_epochs: std::collections::HashMap<String, u64>,

    /// Store-wide HNSW membership epoch, bumped when every model's lane is
    /// dropped at once (`destroy_all_vectors`, the whole-record float vacuum,
    /// `install_recovery_snapshot_locked` when the recovery scope is unknown).
    /// Part of every membership stamp.
    pub(super) hnsw_membership_epoch_all: u64,

    /// Test-only interleave seam for the B-13h install guard: a one-shot hook
    /// the next rebuild attempt (`HnswInstallSite::Rebuild`), query-path load
    /// (`HnswInstallSite::Load`) or exact float-index build
    /// (`HnswInstallSite::ExactBuild`) runs between its table read and its
    /// install. A rebuild or load runs it with the state lock released; the
    /// exact build runs it with the lock held.
    #[cfg(test)]
    pub(super) hnsw_install_interleave: Option<(HnswInstallSite, Box<dyn FnOnce(&VectorStore) + Send>)>,

    /// Test-only interleave seam for the write path: a one-shot hook the next
    /// write runs at its `WriteMirrorSite`: `Routed` or `DeleteBegun` before
    /// the table commit, `Committed` after it, with the state lock released.
    #[cfg(test)]
    pub(super) write_mirror_interleave: Option<(WriteMirrorSite, Box<dyn FnOnce(&VectorStore) + Send>)>,

    /// Cumulative committed shadow payload bytes for the current or most recent
    /// build. Recovery and publication retain it; begin resets, abandon removes.
    /// Exposed via `peak_shadow_storage_bytes` for the §2 peak-storage probe.
    pub(crate) shadow_payload_bytes: std::collections::HashMap<String, i64>,
    /// Kept separately from routing: publication changes a shadow into serving,
    /// but a delayed notification must still count its earlier staged write.
    pub(super) shadow_payload_history: std::collections::HashMap<String, ShadowPayloadHistory>,

    /// Generation of the HNSW graph instance that last answered a `find_nearest_float`
    /// query for each modelID. None (absent entry) if no float query has been served
    /// for that model since this VectorStore was opened. Recorded at answer time from
    /// the graph object, not from a store-level field.
    /// Exposed via `last_served_graph_generation` for test assertions.
    pub(crate) last_served_graph_gen: std::collections::HashMap<String, i64>,

    // ── Admission accounting ─────────────────────────────────────────────────

    /// Total count of admission refusals across all modelIDs since this
    /// `VectorStore` was opened. Incremented by `ensure_float_index_built_locked`
    /// each time the ledger refuses a charge. Exposed via `admission_refusal_count()` for tests.
    pub(super) admission_refusal_count: u64,
}

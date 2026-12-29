//! `VectorStore`: the shared constructor body, `open`, and the sidecar rebuild counter.

use super::*;

impl VectorStore {
    /// Internal constructor. Every constructor, gated or not, delegates here.
    pub(super) fn new_internal(
        storage: Arc<dyn Storage>,
        array_store: Option<ResidentArrayStore>,
        mih_threshold: u32,
        mih_band_count: MIHBandCount,
        deferred_pending_limit: usize,
        hnsw_threshold: u32,
    ) -> Self {
        // Owner name on the ledger: the estate ID plus a per-instance UUID, so
        // two stores over one estate never share charges.
        let ledger_owner = format!("{}/{}", storage.configuration().estate_id, Uuid::new_v4());
        VectorStore {
            admission: shadow_admission(&storage),
            storage,
            hnsw_threshold,
            #[cfg(any(test, feature = "test-support"))]
            float_scan_page_rows_override: std::sync::atomic::AtomicUsize::new(0),
            publication_lock: Arc::new(Mutex::new(())),
            mutation_finished: Arc::new(Condvar::new()),
            observer_shutdown: Mutex::new(None),
            state: Arc::new(Mutex::new(HotState {
                publication_owed: false,
                publication_owed_models: None,
                store_revision: 0,
                mutations_open: 0,
                commit_receiver: None,
                commit_inbox: std::collections::VecDeque::new(),
                commit_queue: std::collections::VecDeque::new(),
                snapshot_commit_prefix: 0,
                commit_error: None,
                #[cfg(any(test, feature = "test-support"))]
                commit_worker_entry_hold: None,
                #[cfg(any(test, feature = "test-support"))]
                commit_worker_admission_probe: None,
                #[cfg(any(test, feature = "test-support"))]
                commit_worker_tick_probe: None,
                commit_positions: std::collections::HashMap::new(),
                commit_inventory_taken: false,
                array_store,
                brute_force_index: BruteForceIndex::new(),
                mih_index: MIHIndex::new(mih_band_count),
                binary_pair_generations: GenerationStamp::new(),
                live_binary_count: 0,
                mih_threshold,
                is_mih_active: false,
                index_built: false,
                deferred_index_active: false,
                deferred_index_dirty: false,
                deferred_live_keys: None,
                deferred_replaced_keys: std::collections::HashSet::new(),
                deferred_pending_records: Vec::new(),
                incremental_publication_count: 0,
                deferred_pending_limit,
                // Float indices are built lazily per modelID on first
                // find_nearest_float; the map starts empty and charges the
                // process-wide ledger.
                float_indices: ResidentFloatIndices::new(
                    ResidentMemoryLedger::shared(), ledger_owner),
                float_index_generations: HashMap::new(),
                // HNSW indices and live counts start empty; loaded from the
                // hnsw_graph table on first qualifying find_nearest_float call.
                hnsw_indices: std::collections::HashMap::new(),
                live_float_counts: std::collections::HashMap::new(),
                hnsw_build_count: std::collections::HashMap::new(),
                hnsw_graph_dirty: std::collections::HashSet::new(),
                sidecar_rebuild_count: 0,
                // Shadow-swap in-memory caches — start empty.
                // Filled per model from the registry by generation_routing_locked
                // on first read or write, and updated by begin, publish, abandon
                // and reclaim as shadow windows are opened and closed.
                serving_generations: std::collections::HashMap::new(),
                shadow_generations: std::collections::HashMap::new(),
                shadow_states: std::collections::HashMap::new(),
                registry_loaded: std::collections::HashSet::new(),
                registry_flips_open: 0,
                registry_flip_epoch: 0,
                hnsw_membership_epochs: std::collections::HashMap::new(),
                hnsw_membership_epoch_all: 0,
                #[cfg(test)]
                hnsw_install_interleave: None,
                #[cfg(test)]
                write_mirror_interleave: None,
                shadow_payload_bytes: std::collections::HashMap::new(),
                shadow_payload_history: std::collections::HashMap::new(),
                last_served_graph_gen: std::collections::HashMap::new(),
                admission_refusal_count: 0,
            })),
        }
    }

    /// Test-only constructor: same as `new_with_threshold` but with a custom
    /// `deferred_pending_limit`. Allows tests to trigger the back-pressure
    /// flush with a small record count, without flooding the index with
    /// production-scale data. `pub` under the `test-support` feature rather
    /// than `pub(crate)` because Rust integration tests (in `tests/`) are
    /// separate crates and cannot see `pub(crate)` items.
    #[cfg(any(test, feature = "test-support"))]
    pub fn new_with_deferred_limit(
        storage: Arc<dyn Storage>,
        sidecar_path: Option<PathBuf>,
        mih_threshold: u32,
        mih_band_count: MIHBandCount,
        deferred_pending_limit: usize,
    ) -> Self {
        let array_store = sidecar_path.map(|p| ResidentArrayStore::new_binary(p));
        Self::new_internal(storage, array_store, mih_threshold, mih_band_count,
                           deferred_pending_limit, HNSW_DEFAULT_THRESHOLD)
    }

    /// Test-only convenience: construct with no sidecar (memory-only resident
    /// array). Equivalent to `new(storage, None)`; compiled only for tests and
    /// the `test-support` feature.
    #[cfg(any(test, feature = "test-support"))]
    pub fn new_no_sidecar(storage: Arc<dyn Storage>) -> Self {
        Self::new(storage, None)
    }

    #[cfg(any(test, feature = "test-support"))]
    pub fn open(storage: Arc<dyn Storage>) -> Result<Self, SynapseKitError> {
        let schema = Self::schema_declaration();
        storage.open(&schema).map_err(SynapseKitError::SchemaStoreFailed)?;
        Ok(VectorStore::new(storage, None))
    }

    /// Number of times the sidecar was detected as stale and rebuilt in
    /// the lifetime of this `VectorStore` instance.
    ///
    /// Zero is the normal path (sidecar was current on reopen). A non-zero
    /// value indicates the sidecar was missing, corrupted, or out of sync
    /// with the `vectors` table at startup. Exposed for test assertions.
    pub fn sidecar_rebuild_count(&self) -> usize {
        self.state.lock().unwrap().sidecar_rebuild_count
    }
}

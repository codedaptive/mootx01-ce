//! `VectorStore`: float-index eviction and HNSW rebuild and compaction entry points.

use super::*;

impl VectorStore {
    /// Evict all per-model float-lane indexes from the in-process heap.
    ///
    /// Safe to call at any time. After eviction the next `find_nearest_float`
    /// or `find_farthest_float` call lazily rebuilds from the `vectors` table
    /// (subject to the resident-memory ledger's admission gate) when
    /// `residency_hint == RamResident`, or uses `float_scan_from_table` directly
    /// when `residency_hint == DiskBacked`. Callers that implement their own
    /// memory-pressure management may call this directly.
    ///
    /// # Admission accounting
    ///
    /// Clearing `float_indices` credits every evicted index's charge back to
    /// the store's `ResidentMemoryLedger`.
    pub fn evict_float_indices(&self) {
        if let Ok(mut state) = self.state.lock() {
            state.float_indices.clear();
            // Also evict HNSW graphs and live counts: the float lane is fully
            // evicted as a unit. The next find_nearest_float rebuilds from the table.
            state.hnsw_indices.clear();
            state.live_float_counts.clear();
        }
    }

    // MARK: - HNSW graph maintenance (rebuild and BETA compaction)

    /// Rebuild the HNSW graph for one modelID partition from current float records.
    ///
    /// Fetches all float32 rows for `model_id` from the `vectors` table and
    /// builds a fresh `HNSWIndex` from them with the parallel deterministic
    /// bulk build (`HNSWIndex::build_bulk`). Persists the rebuilt graph to
    /// the `hnsw_graph` table so the next process open loads it rather than
    /// falling back to exact scan. Increments `hnsw_build_count` — a LOAD
    /// (via `load_hnsw_graph_if_present`) does NOT increment this counter.
    ///
    /// A swap (`publish_shadow_generation`) runs the same rebuild for every
    /// model it swaps once its flip commits, so the graph matches the new
    /// generation's vectors, and retries it when the install guard abandons it.
    ///
    /// If the table has no float rows for `model_id`, any existing graph entry
    /// is removed and the `hnsw_graph` rows for this partition are deleted.
    ///
    /// A call that overlaps an open `publish_shadow_generation` flip changes
    /// nothing: the generation it read may roll back. The publish rebuilds the
    /// models it swaps after its flip commits.
    ///
    /// Install guard (SPEC B-13h): a serving write, delete or invalidation of
    /// `model_id` that lands between the table read and the install bumps the
    /// model's HNSW membership, and the graph built from the older read is
    /// abandoned: neither installed nor persisted, and the call returns
    /// `Ok(())`. The graph a concurrent write already reached stays resident,
    /// or the slot stays empty and the next query loads the persisted topology.
    /// This call makes one attempt and does not retry.
    pub fn rebuild_hnsw_index(&self, model_id: &str) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        self.ensure_commit_observer()?;
        self.apply_commit_notifications(true)?;
        self.rebuild_hnsw_index_attempt(model_id).map(|_| ())
    }

    /// Compact HNSW tombstones for one modelID partition (BETA duty).
    ///
    /// Calls `HNSWIndex::compact()` which rebuilds the live-node graph discarding
    /// tombstoned entries and dead edges, then persists the compacted graph to
    /// the `hnsw_graph` table. Safe to call when no graph exists for `model_id`
    /// (compact is a no-op; persist writes zero rows then returns).
    pub fn compact_hnsw_tombstones(&self, model_id: &str) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        {
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            if let Some(hnsw_idx) = state.hnsw_indices.get_mut(model_id) {
                hnsw_idx.compact();
            }
        } // Release mutex before I/O.
        self.persist_hnsw_graph(model_id)?;
        Ok(())
    }

    /// Compact HNSW tombstones for all active modelID partitions (BETA duty).
    ///
    /// Iterates over all active HNSW graphs and calls `compact_hnsw_tombstones`
    /// for each. Each partition's compacted graph is persisted to the `hnsw_graph`
    /// table. The product caller is the Rust `VectorStoreHNSWAdapter` in AriaMcpKit
    /// (`compact_float_index_tombstones`, `dream_runner.rs`), reached from
    /// DreamingDaemon's BETA cycle through NeuronKit's `HNSWGraphMaintenance` seam.
    pub fn compact_all_hnsw_tombstones(&self) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        // Snapshot model IDs before iterating to avoid borrow conflicts.
        let model_ids: Vec<String> = {
            match self.state.lock() {
                Ok(state) => state.hnsw_indices.keys().cloned().collect(),
                Err(_) => return Ok(()),
            }
        };
        for model_id in &model_ids {
            self.compact_hnsw_tombstones(model_id)?;
        }
        Ok(())
    }
}

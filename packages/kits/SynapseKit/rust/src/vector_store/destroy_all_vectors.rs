//! `VectorStore`: destroying every vector row.

use super::*;

impl VectorStore {
    // -----------------------------------------------------------------------
    // Lifecycle
    // -----------------------------------------------------------------------

    /// Destroy all vector rows. The composed caller is GeniusLocusKit's
    /// `EstateCoordinator::destroy` (`rust/src/coordinator.rs`), which calls
    /// it on the registered vector store.
    ///
    /// Deletes every row from the `vectors` table AND resets the resident
    /// array to empty. After this call the backing storage still exists
    /// (schema intact) but contains no vector data.
    pub fn destroy_all_vectors(&self) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        self.ensure_commit_observer()?;
        let _mutation = self.begin_durable_mutation()?;
        self.storage
            .row_store()
            .delete("vectors", &StoragePredicate::IsTrue)
            .map_err(|e| SynapseKitError::StoreUnavailable(format!("destroy_all_vectors failed: {e}")))?;
        // HNSW lane teardown: a full destroy must leave no
        // graph behind, in memory OR on disk. The persisted hnsw_graph rows
        // describe vectors that no longer exist; delete them here (I/O outside
        // the state lock, matching the vectors delete above).
        self.storage
            .row_store()
            .delete("hnsw_graph", &StoragePredicate::IsTrue)
            .map_err(|e| SynapseKitError::StoreUnavailable(format!("destroy_all_vectors failed: {e}")))?;

        // The registry survives a destroy (it names generations, not rows), so
        // the empty sidecar is stamped with it and the next open accepts the
        // empty array instead of rebuilding it from the empty table.
        let reg_rows = self
            .storage
            .row_store()
            .query("vector_generations", Some(&StoragePredicate::IsTrue), &[], None, None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let current_stamp = Self::generation_stamp_from_rows(&reg_rows);

        // Reset both indexes and live count to empty. The table is now empty.
        let mut state = self.state.lock().map_err(|_| {
            SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
        })?;
        if let Some(ref mut store) = state.array_store {
            store.rebuild_from(&[], current_stamp.clone())?;
            let snap = store.snapshot();
            let (payloads, keys) = Self::array_to_payloads_keys(&snap);
            state.brute_force_index.build(&payloads, &keys)?;
            state.mih_index.build(&payloads, &keys)?;
        } else {
            state.brute_force_index.build(&[], &[])?;
            state.mih_index.build(&[], &[])?;
        }
        state.binary_pair_generations = current_stamp;
        state.live_binary_count = 0;
        state.is_mih_active = false;
        state.index_built = true;
        // Abandon any in-flight deferred-index window — the store is now empty.
        state.deferred_index_active = false;
        state.deferred_index_dirty = false;
        state.deferred_live_keys = None;
        state.deferred_pending_records.clear();
        state.deferred_replaced_keys.clear();
        state.incremental_publication_count = 0;
        // Reset the float indices — every float row was just deleted, so
        // every per-modelID resident float array must be cleared. Dropping all
        // map entries clears every model's index; each rebuilds lazily (and
        // empty) on the next find_nearest_float for that model. HNSW graphs and
        // live counts are cleared alongside: no vectors remain, so no graphs remain.
        // A rebuild or load that read the table before the delete abandons
        // its install (SPEC B-13h install guard).
        Self::bump_all_hnsw_membership(&mut state);
        state.float_indices.clear();
        state.hnsw_indices.clear();
        state.live_float_counts.clear();
        // Dirty flags go with the graphs: every partition's persisted rows
        // were just deleted, so there is nothing left for flush() to persist.
        state.hnsw_graph_dirty.clear();
        Ok(())
    }
}

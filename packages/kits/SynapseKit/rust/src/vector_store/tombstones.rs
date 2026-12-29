//! `VectorStore`: deleting and tombstoning resident rows.

use super::*;

impl VectorStore {
    /// Delete every row at one (item_id, vector_index, model_id) position, in
    /// every generation, from the table and tombstone the matching slots in the
    /// resident array. In tests, the begun-delete seam runs without the state
    /// lock before the table delete.
    pub(super) fn delete_and_tombstone(
        &self,
        item_id: &str,
        vector_index: u32,
        model_id: &str,
    ) -> Result<(), SynapseKitError> {
        let _mutation = self.begin_durable_mutation()?;
        #[cfg(test)]
        self.run_write_mirror_interleave(WriteMirrorSite::DeleteBegun)?;
        self.storage
            .row_store()
            .delete("vectors", &row_predicate(item_id, vector_index, model_id))
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        self.forget_resident(item_id, vector_index, model_id)
    }

    /// The in-memory half of a delete, run once the row delete has committed: drop every resident
    /// copy of the vector at this logical position.
    pub(super) fn forget_resident(&self, item_id: &str, vector_index: u32, model_id: &str) -> Result<(), SynapseKitError> {
        let mut state = self.state.lock().map_err(|_| {
            SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
        })?;
        // The deleted row may have been a float32 vector for this modelID.
        // Invalidate THIS model's float index and HNSW graph. The next query
        // rebuilds the float index; a qualifying HNSW query reloads persisted
        // topology and inserts missing table rows (SPEC B-13h). Other models
        // are untouched. The membership bump makes a rebuild or load that read
        // the deleted row abandon its install.
        Self::bump_hnsw_membership(&mut state, model_id);
        state.float_indices.remove(model_id);
        state.hnsw_indices.remove(model_id);
        state.live_float_counts.remove(model_id);
        // Dirty-flag hygiene: the graph was just dropped, so clear the
        // partition's dirty flag too — otherwise the next flush() sees a dirty
        // partition with no in-memory graph and deletes the still-serviceable
        // persisted hnsw_graph rows (reload re-derives bytes from the vectors
        // table, so those rows can never resurface deleted content).
        state.hnsw_graph_dirty.remove(model_id);
        if !state.index_built {
            return Ok(()); // table delete already applied; array not yet built
        }

        // Resolve the exact VectorRecordKey (which includes model_version —
        // not available at the call site) through the index's per-item slot
        // map: no array copy, no scan.
        let removed = Self::tombstone_resident_matching(&mut state, item_id, |k| {
            k.vector_index == vector_index && k.model_id == model_id
        })?;
        if removed > 0 {
            state.live_binary_count = state.live_binary_count.saturating_sub(removed);
            Self::select_index(&mut state);
        }
        Ok(())
    }

    /// Tombstone every live resident slot of `item_id` whose key satisfies
    /// `matches`, in the array store, the brute-force index and the MIH
    /// index. Returns the number of slots retired.
    ///
    /// The keyed lookup behind every delete path: the brute-force index
    /// keeps a per-item live-slot map, so the cost is the item's own
    /// vectors rather than a copy and scan of the whole resident array.
    /// Does not touch `live_binary_count`; the caller applies the count.
    pub(super) fn tombstone_resident_matching(
        state: &mut HotState,
        item_id: &str,
        matches: impl Fn(&VectorRecordKey) -> bool,
    ) -> Result<u32, SynapseKitError> {
        let mut removed: u32 = 0;
        for owned_key in state.brute_force_index.live_keys_for_item(item_id) {
            if !matches(&owned_key) {
                continue;
            }
            if let Some(ref mut store) = state.array_store {
                store.tombstone(&owned_key)?;
            }
            state.brute_force_index.remove(&owned_key)?;
            state.mih_index.remove(&owned_key)?;
            removed += 1;
        }
        Ok(removed)
    }
}

//! `VectorStore`: deleting one vector or all of an item's vectors.

use super::*;

impl VectorStore {
    /// Remove the row for `(item_id, 0, model_id)`. Idempotent.
    pub fn delete_vector(
        &self,
        item_id: &str,
        model_id: &str,
    ) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        self.publish_if_deferred_dirty()?;
        self.delete_and_tombstone(item_id, 0, model_id)
    }

    /// Delete all rows for `(item_id, model_id)` regardless of vector_index.
    pub fn delete_all_vectors(
        &self,
        item_id: &str,
        model_id: &str,
    ) -> Result<(), SynapseKitError> {
        // Publish any in-flight deferred burst first (see delete_vector).
        let _permit = self.admission.ordinary()?;
        self.publish_if_deferred_dirty()?;
        let _mutation = self.begin_durable_mutation()?;
        let predicate = StoragePredicate::all(vec![
            StoragePredicate::Eq(
                Column::new("vectors", "item_id"),
                TypedValue::Text(item_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("vectors", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
        ]);
        self.storage
            .row_store()
            .delete("vectors", &predicate)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

        let mut state = self.state.lock().map_err(|_| {
            SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
        })?;
        // The deletion may have removed float32 rows for this modelID.
        // Invalidate THIS model's float index so the next find_nearest_float
        // rebuilds from the table (the authoritative source). The delete carries
        // no kind, so a lazy rebuild is the correct coherence path for the float
        // lane. Other models' indices are untouched. HNSW and live count are
        // invalidated alongside so the next qualifying query reloads the
        // persisted topology and inserts the table rows (SPEC B-13h); the
        // membership bump makes an in-flight rebuild or load abandon.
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

        // Retire every resident slot matching (item_id, model_id) through
        // the brute-force index's per-item slot map (the authoritative slot
        // source), in the array store and both indexes.
        let removed_count =
            Self::tombstone_resident_matching(&mut state, item_id, |k| k.model_id == model_id)?;
        state.live_binary_count = state.live_binary_count.saturating_sub(removed_count);
        Self::select_index(&mut state);
        Ok(())
    }
}

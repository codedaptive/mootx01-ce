//! `VectorStore`: deleting vectors by exact key.

use super::*;

impl VectorStore {
    // -----------------------------------------------------------------------
    // Exact-key batch mutation
    // -----------------------------------------------------------------------

    /// Delete exactly the rows named by `keys` — the scoped batch-delete the
    /// shared-content migration uses instead of model-wide teardowns.
    ///
    /// Each key addresses one logical row position (item_id, vector_index,
    /// model_id); every model_version stored at that position is removed.
    /// Rows NOT named are never touched: one model partition may contain
    /// retained/shared keys and removed keys side by side without collateral
    /// mutation.
    pub fn delete_vectors(&self, keys: &[VectorExactKey]) -> Result<(), SynapseKitError> {
        if keys.is_empty() {
            return Ok(());
        }
        // Publish any in-flight deferred burst first so the resident index
        // reflects every appended vector before we tombstone against it.
        let _permit = self.admission.ordinary()?;
        self.publish_if_deferred_dirty()?;

        let _mutation = self.begin_durable_mutation()?;
        let key_set: std::collections::BTreeSet<&VectorExactKey> = keys.iter().collect();
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let row_store = txn.row_store();
                for key in &key_set {
                    let predicate = StoragePredicate::all(vec![
                        StoragePredicate::Eq(
                            Column::new("vectors", "item_id"),
                            TypedValue::Text(key.item_id.clone()),
                        ),
                        StoragePredicate::Eq(
                            Column::new("vectors", "vector_index"),
                            TypedValue::Int(key.vector_index as i64),
                        ),
                        StoragePredicate::Eq(
                            Column::new("vectors", "model_id"),
                            TypedValue::Text(key.model_id.clone()),
                        ),
                    ]);
                    row_store
                        .delete("vectors", &predicate)
                        .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                }
                Ok(())
            },
            |e| SynapseKitError::StoreUnavailable(e.to_string()),
        )?;

        let mut state = self.state.lock().map_err(|_| {
            SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
        })?;
        // Float index coherence: drop ONLY the touched models' cached float
        // indices (and HNSW graphs); other models' indices are untouched.
        // The membership bump makes an in-flight rebuild or load abandon.
        for model_id in key_set
            .iter()
            .map(|k| k.model_id.as_str())
            .collect::<std::collections::BTreeSet<_>>()
        {
            Self::bump_hnsw_membership(&mut state, model_id);
            state.float_indices.remove(model_id);
            state.hnsw_indices.remove(model_id);
            state.live_float_counts.remove(model_id);
            // Dirty-flag hygiene: see delete_and_tombstone.
            state.hnsw_graph_dirty.remove(model_id);
        }
        if !state.index_built {
            return Ok(()); // table delete already applied; array not yet built
        }

        // Binary-lane coherence: tombstone every resident slot whose logical
        // position matches a deleted key, one keyed lookup per distinct item.
        let mut removed_count: u32 = 0;
        for item_id in key_set
            .iter()
            .map(|k| k.item_id.as_str())
            .collect::<std::collections::BTreeSet<_>>()
        {
            removed_count += Self::tombstone_resident_matching(&mut state, item_id, |k| {
                key_set.contains(&VectorExactKey {
                    item_id: k.item_id.clone(),
                    vector_index: k.vector_index,
                    model_id: k.model_id.clone(),
                })
            })?;
        }
        if removed_count > 0 {
            state.live_binary_count = state.live_binary_count.saturating_sub(removed_count);
            Self::select_index(&mut state);
        }
        Ok(())
    }
}

//! `VectorStore`: deleting an item's span rows and reclaiming whole-record float rows.

use super::*;

impl VectorStore {
    /// Remove every span row of `(item_id, model_id)` across all generations.
    /// Used when a drawer is expunged; a content edit goes through
    /// `write_span_vectors` instead, which replaces rather than deletes.
    pub fn delete_span_vectors(&self, item_id: &str, model_id: &str) -> Result<(), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let _mutation = self.begin_durable_mutation()?;
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(
                Column::new("vectors", "item_id"),
                TypedValue::Text(item_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("vectors", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("vectors", "kind"),
                TypedValue::Int(VectorKind::Int8.raw()),
            ),
        ]);
        self.storage
            .row_store()
            .delete("vectors", &predicate)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        Ok(())
    }

    /// Delete every whole-record float row (`kind` 1, the `Float32` payloads
    /// the retired whole-record dense lane read) and every `hnsw_graph` row
    /// (the float lane's graph, rebuilt from those rows and useless without
    /// them), then rebuild the resident binary index and the `.vec` sidecar
    /// from the surviving rows so the sidecar's live count and generation
    /// match the serving table. Returns `(float_rows, graph_rows)`. Kind 0
    /// (binary fingerprints) and kind 2 (int8 spans) are never touched.
    ///
    /// The GLK 1.6 to 1.7 migration capsule calls this once per populated
    /// estate. Idempotent: a vacuumed estate deletes nothing and the rebuild
    /// rewrites an identical sidecar. Never runs inside a query path.
    pub fn reclaim_whole_record_float_rows(&self) -> Result<(usize, usize), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let _mutation = self.begin_durable_mutation()?;
        let row_store = self.storage.row_store();
        let store_err = |e: persistence_kit::StorageError| SynapseKitError::StoreUnavailable(e.to_string());
        let float_rows = row_store
            .delete(
                "vectors",
                &StoragePredicate::Eq(
                    Column::new("vectors", "kind"),
                    TypedValue::Int(VectorKind::Float32.raw()),
                ),
            )
            .map_err(store_err)?;
        let graph_rows = row_store
            .delete("hnsw_graph", &StoragePredicate::IsTrue)
            .map_err(store_err)?;
        self.ensure_commit_observer()?;
        let mut state = self.state.lock().map_err(|_| {
            SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
        })?;
        // The resident float and HNSW state described rows that are gone; a
        // rebuild or load that read them abandons its install (SPEC B-13h
        // install guard).
        Self::bump_all_hnsw_membership(&mut state);
        state.float_indices.clear();
        state.hnsw_indices.clear();
        state.live_float_counts.clear();
        state.hnsw_graph_dirty.clear();
        self.rebuild_binary_index_from_table_locked(&mut state)?;
        Ok((float_rows, graph_rows))
    }
}

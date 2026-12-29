//! `VectorStore`: replacing a model's vectors for an item.

use super::*;

impl VectorStore {
    /// Replace a model's ENTIRE vector set — the BATCH reindex re-embed path,
    /// deliberately SEPARATE from the shared 1-off `add_payloads` /
    /// `delete_all_vectors` (which live captures use unchanged). Those mutate the
    /// resident index PER key, and every `BruteForceIndex::remove`/`add` rebuilds
    /// all partitions (O(n)), so doing tens of thousands of them — a full re-embed —
    /// is O(n²). This path instead writes the durable table in ONE transaction
    /// (bulk delete + plain insert → a single fsync, no per-row existence SELECT)
    /// and rebuilds the resident binary index ONCE from the table (O(n)).
    ///
    /// Errors: `NonFiniteVector` when an input carries a NaN or infinite float
    /// (SPEC B-13g); the model's rows are left untouched.
    pub fn replace_model_vectors(
        &self,
        model_id: &str,
        batch: &[VectorPayloadInput],
    ) -> Result<(), SynapseKitError> {
        // Finite floats only (SPEC B-13g): checked before the delete, so a
        // refused batch leaves the model's rows as they were.
        for input in batch {
            input.payload.require_finite(|| format!("replace_model_vectors({}, {})", input.item_id, input.vector_index))?;
        }
        // Flush any in-flight deferred burst so the table is the single source of
        // truth before the resident index is rebuilt from it below.
        let _permit = self.admission.ordinary()?;
        self.publish_if_deferred_dirty()?;

        let _mutation = self.begin_durable_mutation()?;
        // 1. Durable table writes in ONE transaction: bulk-delete every row for the
        //    model, then plain-INSERT the fresh batch. One BEGIN/COMMIT → a single
        //    fsync for the whole re-embed (per-row autocommit was minutes of
        //    per-row durability syncs). INSERT (not upsert) skips the per-row
        //    existence SELECT — after the bulk delete nothing conflicts. NO
        //    resident-index mutation here; it is rebuilt once in step 2.
        let shadow_generation = self.shadow_generation(model_id)?;
        let write_generation = shadow_generation.unwrap_or(self.serving_generation(model_id)?);
        let model_predicate = StoragePredicate::Eq(Column::new("vectors", "model_id"),
            TypedValue::Text(model_id.to_string()));
        let delete_predicate = match shadow_generation {
            Some(generation) => StoragePredicate::And(vec![model_predicate,
                StoragePredicate::Eq(Column::new("vectors", "generation"), TypedValue::Int(generation))]),
            None => model_predicate,
        };
        let mut shadow_writes = Vec::new();
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let row_store = txn.row_store();
                row_store
                    .delete(
                        "vectors",
                        &delete_predicate,
                    )
                    .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                shadow_writes.clear();
                for input in batch {
                    let id = Uuid::new_v4();
                    if let Some(generation) = shadow_generation {
                        let mut state = self.state.lock()
                            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                        Self::stage_shadow_payload_locked(&mut state, model_id, generation, id, input.payload.bytes.len())?;
                        shadow_writes.push(id);
                    }
                    let mut values = BTreeMap::new();
                    values.insert("id".to_string(), TypedValue::Uuid(id));
                    values.insert("item_id".to_string(), TypedValue::Text(input.item_id.clone()));
                    values.insert("vector_index".to_string(), TypedValue::Int(input.vector_index as i64));
                    values.insert("model_id".to_string(), TypedValue::Text(input.model_id.clone()));
                    values.insert("model_version".to_string(), TypedValue::Text(input.model_version.clone()));
                    values.insert("kind".to_string(), TypedValue::Int(input.payload.kind.raw()));
                    values.insert("dim".to_string(), TypedValue::Int(input.payload.dim as i64));
                    values.insert("payload".to_string(), TypedValue::Blob(input.payload.bytes.clone()));
                    match input.payload.scale {
                        Some(s) => { values.insert("scale".to_string(), TypedValue::Float(s as f64)); }
                        None => { values.insert("scale".to_string(), TypedValue::Null); }
                    }
                    values.insert("filed_at".to_string(), TypedValue::Timestamp(input.filed_at_ms));
                    values.insert("generation".to_string(), TypedValue::Int(write_generation));
                    row_store
                        .insert("vectors", values)
                        .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                }
                Ok(())
            },
            |e| SynapseKitError::StoreUnavailable(e.to_string()),
        )?;

        // Keep the published index untouched until the shadow generation commits.
        if let Some(generation) = shadow_generation {
            let mut state = self.state.lock().map_err(|error|
                SynapseKitError::StoreUnavailable(error.to_string()))?;
            for id in shadow_writes {
                Self::commit_shadow_payload_locked(&mut state, model_id, generation, id);
            }
            return Ok(());
        }

        // 2. Rebuild the resident binary index ONCE from the durable table (O(n)),
        //    and drop this model's float index and HNSW graph: the bulk delete
        //    removed every row they held, so nothing resident is left to insert
        //    the new rows into (SPEC B-3d). The next query rebuilds the float
        //    index; a qualifying HNSW query reloads persisted topology and
        //    inserts missing table rows (SPEC B-13h). The membership bump makes
        //    an in-flight rebuild or load abandon.
        self.ensure_commit_observer()?;
        let mut state = self.state.lock().map_err(|_| {
            SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
        })?;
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
        self.rebuild_binary_index_from_table_locked(&mut state)?;
        Ok(())
    }
}

// Over 150 lines: one function body (reconcile_model_vectors, 190 lines with its docs); splitting it would change logic.
//! `VectorStore`: reconciling a model's vectors against a wanted set.

use super::*;

impl VectorStore {
    /// Reconcile ONE model's partition against an explicit expected key set —
    /// the scoped rebuild the shared-content migration uses instead of
    /// `replace_model_vectors` against shared storage.
    ///
    /// Every row in `expected` is upserted (exact-key idempotent). Every
    /// existing row of `model_id` whose (item_id, vector_index) is NOT named
    /// in `expected` is deleted. Rows of other models are never read or
    /// touched. Returns `(removed, upserted)` counts.
    ///
    /// Errors: `InvalidPayload` when an input's model id differs from
    /// `model_id`, and `NonFiniteVector` when an input carries a NaN or
    /// infinite float (SPEC B-13g); either way nothing is written.
    pub fn reconcile_model_vectors(
        &self,
        model_id: &str,
        expected: &[VectorPayloadInput],
    ) -> Result<(usize, usize), SynapseKitError> {
        if let Some(stray) = expected.iter().find(|i| i.model_id != model_id) {
            return Err(SynapseKitError::InvalidPayload(format!(
                "reconcile_model_vectors(model_id: {model_id}) received an input for \
                 model {} — cross-partition writes are not permitted",
                stray.model_id
            )));
        }
        // Finite floats only (SPEC B-13g): checked before any delete or upsert.
        for input in expected {
            input.payload.require_finite(|| format!("reconcile_model_vectors({}, {})", input.item_id, input.vector_index))?;
        }
        let _permit = self.admission.ordinary()?;
        self.publish_if_deferred_dirty()?;

        let _mutation = self.begin_durable_mutation()?;
        // Read serving_gen BEFORE enumerating existing rows so both the
        // enumeration and the delete predicate are scoped to the same generation.
        // Without this scope, reconcile_model_vectors could
        // enumerate shadow-generation rows as "existing" and then delete them,
        // silently destroying a shadow build in progress.
        let serving_gen = self.serving_generation(model_id)?;

        // Enumerate only the serving-generation keys for this model.
        // Shadow-generation rows are excluded: they are owned by a concurrent
        // shadow build and must not be treated as stale.
        let row_store = self.storage.row_store();
        let enum_pred = StoragePredicate::all(vec![
            StoragePredicate::Eq(
                Column::new("vectors", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Eq(
                Column::new("vectors", "generation"),
                TypedValue::Int(serving_gen),
            ),
        ]);
        let existing_rows = row_store
            .query("vectors", Some(&enum_pred), &[], None, None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let mut existing_keys: std::collections::BTreeSet<VectorExactKey> =
            std::collections::BTreeSet::new();
        for row in &existing_rows {
            let item_id = match row.get("item_id") {
                Some(TypedValue::Text(t)) => t.clone(),
                _ => continue,
            };
            let Some(TypedValue::Int(i)) = row.get("vector_index") else { continue };
            let Ok(vector_index) = u32::try_from(*i) else { continue };
            existing_keys.insert(VectorExactKey {
                item_id,
                vector_index,
                model_id: model_id.to_string(),
            });
        }
        let expected_keys: std::collections::BTreeSet<VectorExactKey> = expected
            .iter()
            .map(|i| VectorExactKey {
                item_id: i.item_id.clone(),
                vector_index: i.vector_index,
                model_id: model_id.to_string(),
            })
            .collect();
        let stale_keys: Vec<&VectorExactKey> =
            existing_keys.difference(&expected_keys).collect();

        // One transaction: delete exactly the stale serving-gen keys, upsert the
        // expected rows. Other models' rows and shadow-gen rows are never touched.
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let row_store = txn.row_store();
                for key in &stale_keys {
                    // Delete predicate scoped to the serving generation so we never
                    // touch a shadow-generation row even if one shares the same
                    // (item_id, vector_index, model_id) position.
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
                        StoragePredicate::Eq(
                            Column::new("vectors", "generation"),
                            TypedValue::Int(serving_gen),
                        ),
                    ]);
                    row_store
                        .delete("vectors", &predicate)
                        .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                }
                // serving_gen is already known (read above, before enumeration).
                for input in expected {
                    let mut values = BTreeMap::new();
                    values.insert("id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
                    values.insert("item_id".to_string(), TypedValue::Text(input.item_id.clone()));
                    values.insert(
                        "vector_index".to_string(),
                        TypedValue::Int(input.vector_index as i64),
                    );
                    values.insert("model_id".to_string(), TypedValue::Text(input.model_id.clone()));
                    values.insert(
                        "model_version".to_string(),
                        TypedValue::Text(input.model_version.clone()),
                    );
                    values.insert("kind".to_string(), TypedValue::Int(input.payload.kind.raw()));
                    values.insert("dim".to_string(), TypedValue::Int(input.payload.dim as i64));
                    values.insert(
                        "payload".to_string(),
                        TypedValue::Blob(input.payload.bytes.clone()),
                    );
                    match input.payload.scale {
                        Some(s) => {
                            values.insert("scale".to_string(), TypedValue::Float(s as f64));
                        }
                        None => {
                            values.insert("scale".to_string(), TypedValue::Null);
                        }
                    }
                    values.insert(
                        "filed_at".to_string(),
                        TypedValue::Timestamp(input.filed_at_ms),
                    );
                    // generation: reconcile always targets the serving generation.
                    values.insert("generation".to_string(), TypedValue::Int(serving_gen));
                    row_store
                        .upsert(
                            "vectors",
                            values,
                            &[
                                "item_id".to_string(),
                                "vector_index".to_string(),
                                "model_id".to_string(),
                                // Conflict columns include generation.
                                "generation".to_string(),
                            ],
                        )
                        .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                }
                Ok(())
            },
            |e| SynapseKitError::StoreUnavailable(e.to_string()),
        )?;

        // Coherence: this model's float index lazily rebuilds from the table;
        // a qualifying HNSW query reloads topology and inserts missing rows
        // (SPEC B-13h). The resident binary index is rebuilt once from the table.
        // The membership bump makes an in-flight rebuild or load abandon.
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
        Ok((stale_keys.len(), expected.len()))
    }
}

//! `VectorStore`: abandoning a shadow generation.

use super::*;

impl VectorStore {
    /// Abort the shadow build for the given model IDs, deleting all rows written
    /// under the active shadow generation.
    ///
    /// For each model: if the registry row's shadow_state is not 'building' or
    /// shadow_generation is NULL, this is a no-op for that model (idempotent).
    /// Otherwise:
    ///   1. Deletes every `vectors` row at (model_id, shadow_generation).
    ///   2. Deletes any `hnsw_graph` rows at (model_id, shadow_generation).
    ///   3. Upserts the registry row: serving_generation UNCHANGED,
    ///      shadow_generation retains the abandoned number, shadow_state = 'abandoned'.
    ///   4. Clears shadow_generations, shadow_states, shadow_payload_bytes and
    ///      shadow_payload_history for the model.
    ///
    /// The retained number keeps begin from reissuing it, including after a reopen
    /// or reclaim (S-288). No vector or graph row remains at the abandoned generation.
    ///
    /// Returns a map from model_id to the count of `vectors` rows deleted.
    pub fn abandon_shadow_generation(
        &self,
        model_ids: &[&str],
    ) -> Result<std::collections::HashMap<String, usize>, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let _mutation = self.begin_durable_mutation()?;
        let row_store = self.storage.row_store();
        let mut summary: std::collections::HashMap<String, usize> = std::collections::HashMap::new();

        for &model_id in model_ids {
            // Query the registry to determine whether a 'building' shadow exists.
            let rows = row_store
                .query(
                    "vector_generations",
                    Some(&StoragePredicate::Eq(
                        Column::new("vector_generations", "model_id"),
                        TypedValue::Text(model_id.to_string()),
                    )),
                    &[],
                    Some(1),
                    None,
                )
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

            let row = match rows.first() {
                Some(r) => r,
                None => continue, // No registry entry: model never began a shadow.
            };

            let shadow_gen = match (row.get("shadow_generation"), row.get("shadow_state")) {
                (Some(TypedValue::Int(sg)), Some(TypedValue::Text(state_str)))
                    if state_str == "building" =>
                {
                    *sg
                }
                _ => continue, // No active 'building' shadow: no-op for this model.
            };

            let serving_gen = match row.get("serving_generation") {
                Some(TypedValue::Int(v)) => *v,
                _ => 0,
            };

            // SAFETY CHECK: never delete a serving-generation row.
            // This invariant must hold even if the registry is corrupt.
            debug_assert_ne!(
                shadow_gen, serving_gen,
                "abandon: shadow_gen must not equal serving_gen"
            );
            if shadow_gen == serving_gen {
                continue;
            }

            // 1. Delete all vectors rows at this shadow generation for this model.
            let vec_pred = StoragePredicate::all(vec![
                StoragePredicate::Eq(
                    Column::new("vectors", "model_id"),
                    TypedValue::Text(model_id.to_string()),
                ),
                StoragePredicate::Eq(
                    Column::new("vectors", "generation"),
                    TypedValue::Int(shadow_gen),
                ),
            ]);
            let deleted = row_store
                .delete("vectors", &vec_pred)
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

            // 2. Delete any hnsw_graph rows written for this shadow generation.
            // (Normally none exist at abandon time — graphs are only persisted at
            // publish — but defensive cleanup handles edge cases.)
            row_store
                .delete(
                    "hnsw_graph",
                    &StoragePredicate::all(vec![
                        StoragePredicate::Eq(
                            Column::new("hnsw_graph", "model_id"),
                            TypedValue::Text(model_id.to_string()),
                        ),
                        StoragePredicate::Eq(
                            Column::new("hnsw_graph", "generation"),
                            TypedValue::Int(shadow_gen),
                        ),
                    ]),
                )
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

            // 3. Retain the abandoned number so begin never reissues it;
            // serving_generation is unchanged.
            let mut values = std::collections::BTreeMap::new();
            values.insert("model_id".to_string(), TypedValue::Text(model_id.to_string()));
            values.insert("serving_generation".to_string(), TypedValue::Int(serving_gen));
            values.insert("shadow_generation".to_string(), TypedValue::Int(shadow_gen));
            values.insert("shadow_state".to_string(), TypedValue::Text("abandoned".to_string()));
            row_store
                .upsert("vector_generations", values, &["model_id".to_string()])
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

            // 4. Clear in-memory caches under the state lock.
            if let Ok(mut state) = self.state.lock() {
                state.shadow_generations.remove(model_id);
                state.shadow_states.remove(model_id);
                state.shadow_payload_bytes.remove(model_id);
                state.shadow_payload_history.remove(model_id);
            }

            if deleted > 0 {
                summary.insert(model_id.to_string(), deleted);
            }
        }
        Ok(summary)
    }
}

//! `VectorStore`: opening a shadow generation.

use super::*;

impl VectorStore {
    // ── Shadow-swap API ───────────────────────────────────────────────────

    /// Begin a shadow generation for the given model IDs.
    ///
    /// For each model: shadow_generation = max(serving_generation,
    /// shadow_generation if non-NULL) + 1, registry row upserted with
    /// shadow_state = 'building'. While a model has an active
    /// shadow, ALL vector writes for that model land tagged with shadow_generation
    /// and bypass all resident structures (resident array, float indices, HNSW).
    /// Models not listed are unaffected.
    ///
    /// Re-entrant begin (crash-mid-build recovery path): if the registry already
    /// has a 'building' shadow for a model, the stale shadow's vector rows are
    /// deleted via `abandon_shadow_generation` before the new generation is
    /// allocated. The allocator includes the shadow_generation retained by an
    /// 'abandoned' row, so max(serving_generation, shadow_generation) + 1 never
    /// reissues that number, even after its rows are deleted. Stale rows must
    /// not persist: reclaim skips 'building' shadows, and these rows are never
    /// at the serving generation.
    ///
    /// Returns a map from model_id to the allocated shadow generation number.
    pub fn begin_shadow_generation(
        &self,
        model_ids: &[&str],
    ) -> Result<std::collections::HashMap<String, i64>, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let _mutation = self.begin_durable_mutation()?;
        let mut result = std::collections::HashMap::new();
        for &model_id in model_ids {
            let serving = self.serving_generation(model_id)?;

            // Query the registry to discover any stale 'building' shadow.
            // Read existing_max BEFORE any abandon so the generation number
            // accounts for the stale shadow even after its rows are deleted
            // (generation numbers must never be re-issued).
            let row_store = self.storage.row_store();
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

            let existing_max = if let Some(row) = rows.first() {
                match row.get("shadow_generation") {
                    Some(TypedValue::Int(sg)) => std::cmp::max(*sg, serving),
                    _ => serving,
                }
            } else {
                serving
            };

            // If a stale 'building' shadow exists, abandon it first: delete its
            // rows and retain its number as 'abandoned'. The next number is
            // max(serving_generation, shadow_generation) + 1. Left in place, those rows
            // would be permanently unreachable (not at serving gen, never promoted,
            // exempt from reclaim because shadow_state='building').
            let has_stale_shadow = rows.first().map(|r| {
                matches!(
                    (r.get("shadow_generation"), r.get("shadow_state")),
                    (Some(TypedValue::Int(_)), Some(TypedValue::Text(s))) if s == "building"
                )
            }).unwrap_or(false);
            if has_stale_shadow {
                self.abandon_shadow_generation(&[model_id])?;
            }

            let new_shadow = existing_max + 1;

            // Upsert the registry row: serving_generation unchanged, new shadow
            // allocated, state set to 'building'.
            let mut values = std::collections::BTreeMap::new();
            values.insert("model_id".to_string(), TypedValue::Text(model_id.to_string()));
            values.insert("serving_generation".to_string(), TypedValue::Int(serving));
            values.insert("shadow_generation".to_string(), TypedValue::Int(new_shadow));
            values.insert("shadow_state".to_string(), TypedValue::Text("building".to_string()));
            row_store
                .upsert("vector_generations", values, &["model_id".to_string()])
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

            // Update in-memory caches under the state lock.
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            state.serving_generations.insert(model_id.to_string(), serving);
            state.shadow_generations.insert(model_id.to_string(), new_shadow);
            state.shadow_states.insert(model_id.to_string(), "building".to_string());
            state.shadow_payload_bytes.insert(model_id.to_string(), 0);
            state.shadow_payload_history.insert(model_id.to_string(), ShadowPayloadHistory {
                epoch: self.admission.epoch(), generation: new_shadow, pending: std::collections::HashMap::new(),
            });
            drop(state);

            result.insert(model_id.to_string(), new_shadow);
        }
        Ok(result)
    }
}

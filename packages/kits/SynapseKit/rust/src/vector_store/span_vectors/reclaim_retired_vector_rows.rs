//! `VectorStore`: reclaiming retired vector rows.

use super::*;

impl VectorStore {
    /// Delete the rows `mootx01 upgrade` reclaims: every row of the retired
    /// model ids, and every row whose generation is not its model's serving
    /// generation. Returns `(retired_model_rows, non_serving_rows)`.
    ///
    /// Models with a shadow build in flight (`shadow_state == "building"`)
    /// are left alone: their shadow rows are work in progress, not garbage.
    /// Matching `hnsw_graph` rows go with their vectors. When anything was
    /// deleted, the retired models' float indices and HNSW lanes are dropped
    /// and the resident BINARY index is rebuilt from the table. Float indices
    /// and HNSW lanes of models that only lost non-serving rows are left as
    /// they are. `mootx01 upgrade` calls this on the storage's one store from
    /// `shared_for`, so a float index or HNSW lane that any other holder of
    /// the same storage built is the one dropped and released here. Never
    /// runs inside a query path.
    pub fn reclaim_retired_vector_rows(
        &self,
        retired_model_ids: &[&str],
    ) -> Result<(usize, usize), SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let _mutation = self.begin_durable_mutation()?;
        let row_store = self.storage.row_store();
        let store_err = |e: persistence_kit::StorageError| SynapseKitError::StoreUnavailable(e.to_string());
        let mut retired_rows = 0usize;
        if !retired_model_ids.is_empty() {
            let ids: Vec<TypedValue> = retired_model_ids
                .iter()
                .map(|s| TypedValue::Text(s.to_string()))
                .collect();
            retired_rows = row_store
                .delete(
                    "vectors",
                    &StoragePredicate::In(Column::new("vectors", "model_id"), ids.clone()),
                )
                .map_err(store_err)?;
            row_store
                .delete(
                    "hnsw_graph",
                    &StoragePredicate::In(Column::new("hnsw_graph", "model_id"), ids),
                )
                .map_err(store_err)?;
        }

        // Serving generation per registered model; models with an active
        // shadow build are skipped entirely.
        let mut serving_by_model: BTreeMap<String, i64> = BTreeMap::new();
        let mut building: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        let registry = row_store
            .query("vector_generations", None, &[], None, None)
            .map_err(store_err)?;
        for row in &registry {
            let model = match row.get("model_id") {
                Some(TypedValue::Text(s)) => s.clone(),
                _ => continue,
            };
            if let Some(TypedValue::Int(gen)) = row.get("serving_generation") {
                serving_by_model.insert(model.clone(), *gen);
            }
            if let Some(TypedValue::Text(state)) = row.get("shadow_state") {
                if state == "building" {
                    building.insert(model);
                }
            }
        }
        // Distinct (model, generation) pairs present in the table, read
        // through a two-column projection so no payload is materialised.
        let pair_rows = row_store
            .query_projected("vectors", &["model_id", "generation"], None, &[], None, None)
            .map_err(store_err)?;
        let mut seen: std::collections::BTreeSet<(String, i64)> = std::collections::BTreeSet::new();
        let mut stale: Vec<(String, i64)> = Vec::new();
        for row in &pair_rows {
            let model = match row.get("model_id") {
                Some(TypedValue::Text(s)) => s.clone(),
                _ => continue,
            };
            let generation = match row.get("generation") {
                Some(TypedValue::Int(g)) => *g,
                _ => 0,
            };
            if !seen.insert((model.clone(), generation)) || building.contains(&model) {
                continue;
            }
            // Unregistered models serve generation 0 (never swapped).
            if generation != serving_by_model.get(&model).copied().unwrap_or(0) {
                stale.push((model, generation));
            }
        }
        let mut non_serving_rows = 0usize;
        for (model, generation) in &stale {
            non_serving_rows += row_store
                .delete(
                    "vectors",
                    &StoragePredicate::And(vec![
                        StoragePredicate::Eq(
                            Column::new("vectors", "model_id"),
                            TypedValue::Text(model.clone()),
                        ),
                        StoragePredicate::Eq(
                            Column::new("vectors", "generation"),
                            TypedValue::Int(*generation),
                        ),
                    ]),
                )
                .map_err(store_err)?;
            row_store
                .delete(
                    "hnsw_graph",
                    &StoragePredicate::And(vec![
                        StoragePredicate::Eq(
                            Column::new("hnsw_graph", "model_id"),
                            TypedValue::Text(model.clone()),
                        ),
                        StoragePredicate::Eq(
                            Column::new("hnsw_graph", "generation"),
                            TypedValue::Int(*generation),
                        ),
                    ]),
                )
                .map_err(store_err)?;
        }
        if retired_rows + non_serving_rows > 0 {
            self.ensure_commit_observer()?;
            let mut state = self.state.lock().map_err(|_| {
                SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
            })?;
            for id in retired_model_ids {
                // A rebuild or load that read the retired rows abandons its
                // install (SPEC B-13h install guard).
                Self::bump_hnsw_membership(&mut state, id);
                state.float_indices.remove(*id);
                state.hnsw_indices.remove(*id);
                state.live_float_counts.remove(*id);
                state.hnsw_graph_dirty.remove(*id);
            }
            self.rebuild_binary_index_from_table_locked(&mut state)?;
        }
        Ok((retired_rows, non_serving_rows))
    }
}

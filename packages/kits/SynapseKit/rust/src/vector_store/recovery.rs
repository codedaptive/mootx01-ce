//! `VectorStore`: recovering the resident index from the table.

use super::*;

impl VectorStore {
    /// Read one committed snapshot and retry until its revision can install;
    /// retained notifications and owed models determine which float lanes drop.
    pub(super) fn recover_resident_index(&self) -> Result<(), SynapseKitError> {
        loop {
            let revision = {
                let mut state = self.state.lock()
                    .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                while state.mutations_open != 0 {
                    state = self.mutation_finished.wait(state)
                        .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                }
                Self::collect_commit_notifications(&mut state);
                state.store_revision
            };
            let (registry, rows) = self.read_committed_resident_rows(None)?;
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            Self::collect_commit_notifications(&mut state);
            if state.store_revision != revision || state.mutations_open != 0 { continue; }
            return Self::install_recovery_snapshot_locked(&mut state, &registry, &rows);
        }
    }

    /// Models recovery must invalidate: serving queued changes, owed models and
    /// generation-stale lanes. An unresolved address or unknown debt means all.
    pub(super) fn recovered_float_models_locked(state: &HotState, generations: &GenerationStamp)
        -> Option<BTreeSet<String>> {
        let mut models = state.publication_owed_models.clone()?;
        for (index, change) in state.commit_queue.iter().enumerate() {
            let (position, generation) = match Self::queued_commit_address(state, index, change) {
                Ok(Some(address)) => address,
                Ok(None) | Err(_) => return None,
            };
            if generation == generations.get(&position.model_id).copied().unwrap_or(0) {
                models.insert(position.model_id);
            }
        }
        // Exact installs record both a stamp and a live count. Include counts
        // to treat an unstamped resident as stale, and stamps even when a graph
        // rebuild has cleared its count after reading an empty partition.
        for model in state.float_index_generations.keys().chain(state.live_float_counts.keys()) {
            if state.float_indices.contains_key(model)
                && state.float_index_generations.get(model).copied()
                    != Some(generations.get(model).copied().unwrap_or(0)) {
                models.insert(model.clone());
            }
        }
        for (model, graph) in &state.hnsw_indices {
            if graph.generation() != generations.get(model).copied().unwrap_or(0) {
                models.insert(model.clone());
            }
        }
        Some(models)
    }

    /// Install under the validated revision lock, dropping only changed, owed
    /// or stale float lanes when every queued address and the debt scope are known.
    pub(super) fn install_recovery_snapshot_locked(
        state: &mut HotState, registry: &[StorageRow], rows: &[StorageRow],
    ) -> Result<(), SynapseKitError> {
        let generations = Self::generation_stamp_from_rows(registry);
        let mut records = Vec::new();
        for row in rows {
            let Ok((position, generation)) = Self::commit_address(&row.values) else { continue };
            if generation == generations.get(&position.model_id).copied().unwrap_or(0) {
                if let Some(record) = decode_stored_vector_light(row)? { records.push(record); }
            }
        }
        records.sort_by(|a, b| a.0.cmp(&b.0));
        let dropped_models = Self::recovered_float_models_locked(state, &generations);
        Self::remember_commit_positions(state, rows);
        // Only regenerable caches are written here. Keep owed set through
        // every fallible build, including a sidecar failure on the retry.
        if let Some(store) = state.array_store.as_mut() {
            store.rebuild_from(&records, generations.clone())?;
        }
        let (keys, payloads): (Vec<_>, Vec<_>) = records.into_iter()
            .map(|(key, bytes)| (key, Self::binary_payload(&bytes))).unzip();
        state.brute_force_index.build(&payloads, &keys)?;
        state.mih_index.build(&payloads, &keys)?;
        state.binary_pair_generations = generations;
        state.live_binary_count = u32::try_from(keys.len())
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        Self::restore_generation_routes_locked(state, registry);
        // Scoped drops preserve unrelated lanes and membership stamps. Unknown
        // debt or an unresolved queued address invalidates every lane instead.
        match dropped_models {
            Some(models) => {
                for model in models {
                    Self::drop_float_lane_locked(state, &model);
                    state.last_served_graph_gen.remove(&model);
                }
            }
            None => {
                Self::bump_all_hnsw_membership(state);
                state.float_indices.clear();
                state.hnsw_indices.clear();
                state.live_float_counts.clear();
                state.hnsw_graph_dirty.clear();
                state.last_served_graph_gen.clear();
            }
        }
        state.index_built = true;
        state.deferred_index_active = false;
        state.deferred_index_dirty = false;
        state.deferred_pending_records.clear();
        state.deferred_replaced_keys.clear();
        state.deferred_live_keys = None;
        state.incremental_publication_count = 0;
        Self::select_index(state);
        state.snapshot_commit_prefix = state.commit_queue.len();
        state.publication_owed = false;
        state.publication_owed_models = None;
        Ok(())
    }

    /// Restore routing from the committed registry without rewriting build
    /// history: surviving rows cannot recover replaced or deleted payload writes.
    pub(super) fn restore_generation_routes_locked(state: &mut HotState, registry: &[StorageRow]) {
        state.serving_generations.clear();
        state.shadow_generations.clear();
        state.shadow_states.clear();
        state.registry_loaded.clear();
        Self::serving_gen_predicate_core(registry, state, true);
        for row in registry {
            let Some(TypedValue::Text(model)) = row.get("model_id") else { continue };
            state.registry_loaded.insert(model.clone());
            if let Some(TypedValue::Text(status)) = row.get("shadow_state") {
                state.shadow_states.insert(model.clone(), status.clone());
                if let ("building", Some(TypedValue::Int(generation))) =
                    (status.as_str(), row.get("shadow_generation")) {
                    state.shadow_generations.insert(model.clone(), *generation);
                }
            }
        }
    }
}

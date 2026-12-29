//! `VectorStore`: serving and shadow generation lookups.

use super::*;

impl VectorStore {
    /// The serving generation the `vector_generations` row for `model_id`
    /// records, read through `row_store` with no cache involved: 0 when the
    /// model has no registry row. A transaction block passes its own store so
    /// the read joins the block.
    pub(super) fn registry_serving_generation(
        row_store: &dyn persistence_kit::RowStore,
        model_id: &str,
    ) -> Result<i64, SynapseKitError> {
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
        Ok(match rows.first().and_then(|r| r.get("serving_generation")) {
            Some(TypedValue::Int(v)) => *v,
            _ => 0,
        })
    }

    /// Return the current serving generation for `model_id`.
    ///
    /// Reads from the in-memory cache first; on a cache miss, queries the
    /// `vector_generations` table and populates the cache. Absent registry row
    /// means generation 0 (the pre-swap baseline — all estates start here).
    pub fn serving_generation(&self, model_id: &str) -> Result<i64, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        // Fast path: already cached in HotState.
        let epoch = {
            let state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            if let Some(&gen) = state.serving_generations.get(model_id) {
                return Ok(gen);
            }
            state.registry_flip_epoch
        };
        // Slow path: query the registry table.
        let rows = self.storage.row_store()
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

        let gen = match rows.first().and_then(|r| r.get("serving_generation")) {
            Some(TypedValue::Int(v)) => *v,
            _ => 0,
        };
        // Populate the cache unless a publish flip overlapped the read.
        if let Ok(mut state) = self.state.lock() {
            if Self::registry_read_is_committed(&state, epoch) {
                state.serving_generations.insert(model_id.to_string(), gen);
            }
        }
        Ok(gen)
    }

    /// Return the active shadow generation for `model_id` if one is in flight.
    ///
    /// Returns `None` when no 'building' shadow exists (never-swapped models,
    /// or after publish). Reads from the in-memory cache first; queries the
    /// registry table on a miss.
    pub(super) fn shadow_generation(&self, model_id: &str) -> Result<Option<i64>, SynapseKitError> {
        // Fast path: cached.
        let epoch = {
            let state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            if let Some(&sg) = state.shadow_generations.get(model_id) {
                return Ok(Some(sg));
            }
            state.registry_flip_epoch
        };
        // Slow path: registry query.
        let rows = self.storage.row_store()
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
            None => return Ok(None),
        };
        // Only 'building' shadows are active. 'pending-reclaim' is not.
        match (row.get("shadow_generation"), row.get("shadow_state")) {
            (Some(TypedValue::Int(sg)), Some(TypedValue::Text(state_str)))
                if state_str == "building" =>
            {
                let sg = *sg;
                if let Ok(mut state) = self.state.lock() {
                    if Self::registry_read_is_committed(&state, epoch) {
                        state.shadow_generations.insert(model_id.to_string(), sg);
                        state.shadow_states.insert(model_id.to_string(), state_str.clone());
                    }
                }
                Ok(Some(sg))
            }
            _ => {
                // Not building — remove any stale cache entry.
                if let Ok(mut state) = self.state.lock() {
                    state.shadow_generations.remove(model_id);
                }
                Ok(None)
            }
        }
    }
}

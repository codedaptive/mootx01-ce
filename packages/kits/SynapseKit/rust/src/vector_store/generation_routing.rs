//! `VectorStore`: routing a write to its serving or shadow generation.

use super::*;

impl VectorStore {
    /// Return `(serving_generation, building_shadow_generation)` for
    /// `model_id`, with the state lock held by the caller.
    ///
    /// The registry caches (`serving_generations`, `shadow_generations`,
    /// `shadow_states`) start empty on open. The first call for a model reads
    /// its `vector_generations` row through `row_store`, fills all three caches
    /// from it, and records the model in `registry_loaded`, unless a publish
    /// flip's transaction is open: then the row answers this call and nothing
    /// is cached (see `registry_flips_open`). Later calls answer from the caches, which begin, publish, abandon and reclaim keep in step
    /// with the rows they write. The marker is separate from
    /// `serving_generations` because `serving_gen_predicate_core` fills that map
    /// alone, so a cached serving entry does not show the shadow caches were read.
    ///
    /// `row_store` is the store the caller is working through: a write inside a
    /// caller's transaction passes that transaction's store so the registry
    /// read joins it.
    ///
    /// Absent registry row: serving generation 0, no shadow. Only a 'building'
    /// shadow is returned; a 'pending-reclaim' state is cached in
    /// `shadow_states` but returns `None`, so writes route to serving.
    pub(super) fn generation_routing_locked(
        state: &mut HotState,
        model_id: &str,
        row_store: &dyn persistence_kit::RowStore,
    ) -> Result<(i64, Option<i64>), SynapseKitError> {
        if !state.registry_loaded.contains(model_id) {
            // The state lock is held across this read, so no flip opens or
            // closes during it: the read is committed exactly when no flip is
            // open now. Otherwise it answers this call and is not cached.
            let cacheable = state.registry_flips_open == 0;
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
            let row = rows.first();
            let serving = match row.and_then(|r| r.get("serving_generation")) {
                Some(TypedValue::Int(v)) => *v,
                _ => 0,
            };
            if !cacheable {
                let shadow = match (
                    row.and_then(|r| r.get("shadow_generation")),
                    row.and_then(|r| r.get("shadow_state")),
                ) {
                    (Some(TypedValue::Int(sg)), Some(TypedValue::Text(s))) if s == "building" => Some(*sg),
                    _ => None,
                };
                return Ok((serving, shadow));
            }
            state.serving_generations.insert(model_id.to_string(), serving);
            match (
                row.and_then(|r| r.get("shadow_generation")),
                row.and_then(|r| r.get("shadow_state")),
            ) {
                (Some(TypedValue::Int(sg)), Some(TypedValue::Text(s))) if s == "building" => {
                    state.shadow_generations.insert(model_id.to_string(), *sg);
                    state.shadow_states.insert(model_id.to_string(), s.clone());
                }
                (_, Some(TypedValue::Text(s))) => {
                    state.shadow_generations.remove(model_id);
                    state.shadow_states.insert(model_id.to_string(), s.clone());
                }
                _ => {
                    state.shadow_generations.remove(model_id);
                    state.shadow_states.remove(model_id);
                }
            }
            state.registry_loaded.insert(model_id.to_string());
        }
        let serving = state.serving_generations.get(model_id).copied().unwrap_or(0);
        let shadow = match (
            state.shadow_generations.get(model_id),
            state.shadow_states.get(model_id).map(String::as_str),
        ) {
            (Some(&sg), Some("building")) => Some(sg),
            _ => None,
        };
        Ok((serving, shadow))
    }

    /// Build a serving-generation predicate from already-fetched registry rows
    /// and update the in-memory cache in one pass.
    ///
    /// Callable from locked contexts (state mutex already held): callers fetch
    /// the registry rows themselves, pass their `&mut HotState`, and receive the
    /// predicate without touching the mutex again. Also used by
    /// `serving_gen_predicate()` after locking.
    ///
    /// Delegates predicate construction to `build_serving_gen_predicate` and then
    /// reflects the fetched values into `state.serving_generations` so the cache
    /// stays current with the durable registry after every index build.
    pub(super) fn serving_gen_predicate_core(
        reg_rows: &[StorageRow],
        state: &mut HotState,
        cacheable: bool,
    ) -> StoragePredicate {
        // Refresh the in-memory cache from the durable registry while we have
        // the rows in hand. This keeps the cache current for subsequent write-path
        // routing without a separate DB query. Rows read while a publish flip
        // was open (`cacheable` false) may hold the uncommitted flip and are
        // used for the predicate only.
        for row in reg_rows {
            if !cacheable {
                break;
            }
            if let (Some(TypedValue::Text(mid)), Some(TypedValue::Int(sg))) = (
                row.get("model_id"),
                row.get("serving_generation"),
            ) {
                state.serving_generations.insert(mid.clone(), *sg);
            }
        }
        Self::build_serving_gen_predicate(reg_rows)
    }
}

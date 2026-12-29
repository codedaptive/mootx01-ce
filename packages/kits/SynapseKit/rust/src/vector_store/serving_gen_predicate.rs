//! `VectorStore`: serving-generation predicates over the registry.

use super::*;

impl VectorStore {
    /// Build a serving-generation predicate from already-fetched `vector_generations`
    /// registry rows. Pure function: touches no mutex, no storage, no mutable state.
    ///
    /// This is the single authoritative predicate definition for the binary lane.
    /// Called by `serving_gen_predicate_core` (locked context) and directly by
    /// `serving_gen_predicate` (unlocked context, mutex-poisoned fallback).
    ///
    /// Predicate shape:
    ///   (model_id NOT IN known AND generation = 0)
    ///   OR (model_id = M1 AND generation = SG1)
    ///   OR ...
    pub(super) fn build_serving_gen_predicate(reg_rows: &[StorageRow]) -> StoragePredicate {
        if reg_rows.is_empty() {
            // No registry entries: all models are at generation 0 (pre-swap baseline).
            return StoragePredicate::Eq(
                Column::new("vectors", "generation"),
                TypedValue::Int(0),
            );
        }
        let mut known_model_ids: Vec<TypedValue> = Vec::new();
        let mut per_model_clauses: Vec<StoragePredicate> = Vec::new();
        for row in reg_rows {
            let mid = match row.get("model_id") {
                Some(TypedValue::Text(s)) => s.clone(),
                _ => continue,
            };
            let sg = match row.get("serving_generation") {
                Some(TypedValue::Int(v)) => *v,
                _ => continue,
            };
            known_model_ids.push(TypedValue::Text(mid.clone()));
            per_model_clauses.push(StoragePredicate::all(vec![
                StoragePredicate::Eq(
                    Column::new("vectors", "model_id"),
                    TypedValue::Text(mid),
                ),
                StoragePredicate::Eq(
                    Column::new("vectors", "generation"),
                    TypedValue::Int(sg),
                ),
            ]));
        }
        if known_model_ids.is_empty() {
            // Registry rows had no parseable model_id/serving_generation: fall back to gen 0.
            return StoragePredicate::Eq(
                Column::new("vectors", "generation"),
                TypedValue::Int(0),
            );
        }
        let unknown_clause = StoragePredicate::all(vec![
            StoragePredicate::Not(Box::new(StoragePredicate::In(
                Column::new("vectors", "model_id"),
                known_model_ids,
            ))),
            StoragePredicate::Eq(
                Column::new("vectors", "generation"),
                TypedValue::Int(0),
            ),
        ]);
        let mut all_clauses = vec![unknown_clause];
        all_clauses.extend(per_model_clauses);
        StoragePredicate::any(all_clauses)
    }

    /// The serving-generation stamp of the sidecar: `model_id` to
    /// `serving_generation` for every parseable `vector_generations` row, the
    /// same rows `build_serving_gen_predicate` scopes the table reads with.
    /// A sidecar is accepted at open only when its header stamp equals this
    /// map (see `ensure_index_built_locked`).
    pub(super) fn generation_stamp_from_rows(reg_rows: &[StorageRow]) -> GenerationStamp {
        let mut stamp = GenerationStamp::new();
        for row in reg_rows {
            if let (Some(TypedValue::Text(mid)), Some(TypedValue::Int(sg))) =
                (row.get("model_id"), row.get("serving_generation"))
            {
                stamp.insert(mid.clone(), *sg);
            }
        }
        stamp
    }

    /// Build a generation predicate for table-wide queries that read from
    /// multiple model_ids (e.g. `recent_item_ids`, `find_by_keyword`,
    /// `fetch_all_binary_records`).
    ///
    /// Returns a predicate that accepts ONLY serving-generation rows for each
    /// model registered in `vector_generations`, plus generation = 0 for any
    /// model_id not in the registry (the default for pre-migration rows and
    /// never-swapped models).
    ///
    /// Updates the in-memory serving-generation cache as a side effect.
    /// Delegates predicate construction to `serving_gen_predicate_core`
    /// (cache-updating) or `build_serving_gen_predicate` (cache-bypass fallback
    /// when the mutex is poisoned — a store-fatal condition, but safe to continue).
    pub(super) fn serving_gen_predicate(&self) -> Result<StoragePredicate, SynapseKitError> {
        let epoch = self.registry_flip_epoch()?;
        let reg_rows = self
            .storage
            .row_store()
            .query(
                "vector_generations",
                Some(&StoragePredicate::IsTrue),
                &[],
                None,
                None,
            )
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

        // Lock briefly to update the in-memory cache via serving_gen_predicate_core.
        // On mutex-poison fall back to the pure predicate builder (no cache update).
        let pred = match self.state.lock() {
            Ok(mut state) => {
                let cacheable = Self::registry_read_is_committed(&state, epoch);
                Self::serving_gen_predicate_core(&reg_rows, &mut state, cacheable)
            }
            Err(_) => Self::build_serving_gen_predicate(&reg_rows),
        };
        Ok(pred)
    }
}

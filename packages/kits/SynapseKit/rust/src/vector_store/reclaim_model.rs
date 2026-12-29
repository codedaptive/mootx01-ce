//! `VectorStore`: reclaiming one model's superseded rows.

use super::*;

impl VectorStore {
    /// Reclaim one model's superseded rows through `row_store`, a transaction
    /// block's store, so the keep-set and the deletes see one registry state.
    ///
    /// Reads the model's `vector_generations` row, keeps its serving generation
    /// and its 'building' shadow generation (if any), and deletes every other
    /// generation's `vectors` rows (at most `batch_limit` of them when bounded).
    /// An unbounded pass also deletes the other generations' `hnsw_graph` rows
    /// and clears a 'pending-reclaim' state; a bounded pass leaves both for the
    /// next pass. Returns the `vectors` rows deleted and whether the
    /// 'pending-reclaim' state was cleared. Idempotent: re-running finds
    /// nothing to delete.
    pub(super) fn reclaim_model(
        model_id: &str,
        batch_limit: Option<usize>,
        row_store: &dyn persistence_kit::RowStore,
    ) -> Result<(usize, bool), SynapseKitError> {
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
        let Some(row) = rows.first() else { return Ok((0, false)) };
        let serving_gen = match row.get("serving_generation") {
            Some(TypedValue::Int(v)) => *v,
            _ => return Ok((0, false)),
        };

        // A 'building' shadow is active whichever process began it, so its
        // generation is kept. A 'pending-reclaim' row has a NULL
        // shadow_generation, so only the serving generation is kept for it.
        let active_shadow: Option<i64> = match (
            row.get("shadow_generation"),
            row.get("shadow_state"),
        ) {
            (Some(TypedValue::Int(sg)), Some(TypedValue::Text(state)))
                if state == "building" =>
            {
                Some(*sg)
            }
            _ => None,
        };

        // Build the superseded-row predicate: model_id = X AND generation ≠ serving
        // AND (if a shadow is building) generation ≠ that shadow.
        let mut pred_parts = vec![
            StoragePredicate::Eq(
                Column::new("vectors", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Not(Box::new(StoragePredicate::Eq(
                Column::new("vectors", "generation"),
                TypedValue::Int(serving_gen),
            ))),
        ];
        if let Some(active) = active_shadow {
            pred_parts.push(StoragePredicate::Not(Box::new(StoragePredicate::Eq(
                Column::new("vectors", "generation"),
                TypedValue::Int(active),
            ))));
        }
        let pred = StoragePredicate::all(pred_parts);

        if let Some(cap) = batch_limit {
            // Bounded pass: SELECT ids LIMIT cap → DELETE WHERE IN (ids).
            // Cannot use DELETE…LIMIT directly: SQLITE_ENABLE_UPDATE_DELETE_LIMIT
            // is absent in PersistenceKit-bundled SQLite. Registry state is NOT
            // cleared: the operation is explicitly partial, so 'pending-reclaim'
            // stays for the next unbounded pass to finish and clear.
            let id_rows = row_store
                .query("vectors", Some(&pred), &[], Some(cap), None)
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            if id_rows.is_empty() {
                // No superseded rows remain — bounded pass is a no-op.
                return Ok((0, false));
            }
            let ids: Vec<TypedValue> = id_rows
                .iter()
                .filter_map(|r| r.get("id").cloned())
                .collect();
            // Delete exactly the fetched rows. `cap` is the caller's, so the
            // id list is deleted IN_LIST_CHUNK_SIZE ids per statement.
            let model_only = StoragePredicate::Eq(
                Column::new("vectors", "model_id"),
                TypedValue::Text(model_id.to_string()),
            );
            let deleted = persistence_kit::delete_in_chunks(
                row_store,
                "vectors",
                &Column::new("vectors", "id"),
                &ids,
                Some(&model_only),
            )
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            return Ok((deleted, false));
        }

        // Unbounded path: delete all superseded rows for this model.
        let deleted = row_store
            .delete("vectors", &pred)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

        // Delete hnsw_graph rows at any generation other than serving and the
        // building shadow, the same keep-set as the vectors predicate above.
        let mut graph_parts = vec![
            StoragePredicate::Eq(
                Column::new("hnsw_graph", "model_id"),
                TypedValue::Text(model_id.to_string()),
            ),
            StoragePredicate::Not(Box::new(StoragePredicate::Eq(
                Column::new("hnsw_graph", "generation"),
                TypedValue::Int(serving_gen),
            ))),
        ];
        if let Some(active) = active_shadow {
            graph_parts.push(StoragePredicate::Not(Box::new(StoragePredicate::Eq(
                Column::new("hnsw_graph", "generation"),
                TypedValue::Int(active),
            ))));
        }
        row_store
            .delete("hnsw_graph", &StoragePredicate::all(graph_parts))
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

        // Clear 'pending-reclaim' state from the registry row read above.
        if !matches!(row.get("shadow_state"), Some(TypedValue::Text(s)) if s == "pending-reclaim") {
            return Ok((deleted, false));
        }
        let mut values = std::collections::BTreeMap::new();
        values.insert("model_id".to_string(), TypedValue::Text(model_id.to_string()));
        values.insert("serving_generation".to_string(), TypedValue::Int(serving_gen));
        values.insert("shadow_generation".to_string(), TypedValue::Null);
        values.insert("shadow_state".to_string(), TypedValue::Null);
        row_store
            .upsert("vector_generations", values, &["model_id".to_string()])
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        Ok((deleted, true))
    }
}

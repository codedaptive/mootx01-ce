//! `VectorStore`'s float-lane apply, shared by every serving write: the single
//! write's mirror, the batch mirror (SPEC B-3b) and the commit-notification
//! install (SPEC B-3f). Graph membership follows every write (SPEC B-13h).
use super::*;

/// One serving position and the row the table holds there: its payload and
/// model version, or `None` when no decodable serving row is there.
pub(super) type ServingFloatRow = (VectorExactKey, Option<(VectorPayload, String)>);

impl VectorStore {
    /// Apply `rows`, in order, to the resident float lanes, with the state
    /// lock held by the caller. `generations` gives each model the serving
    /// generation its rows were read or routed under (absent: 0).
    ///
    /// A float32 row enters only lanes stamped with its generation: a resident
    /// exact index or graph stamped otherwise drops the model's lane first
    /// (SPEC B-13h lane generation). Each model with a float row gets a
    /// membership bump in this lock section, so a rebuild, load or exact build
    /// that read the table before it abandons its install (install guard). A
    /// built exact index retires every live slot at the position, under any
    /// model version, then adds the row; the live float count grows only when
    /// nothing was replaced, so HNSW activates when the live set itself reaches
    /// the threshold. A resident graph follows the row whether or not the exact
    /// index is built: one that already holds a live node for the item with the
    /// same float bits keeps it, with no insert and no dirty mark; otherwise
    /// `insert` supersedes the item's prior node and the partition is marked
    /// dirty so `flush()` persists it. Incremental inserts keep arrival order
    /// (SPEC B-13b). With neither lane resident the next float query builds or
    /// loads from the table. Any other row, or none, drops the model's float
    /// lane (change of kind).
    pub(super) fn apply_serving_float_rows_locked(
        state: &mut HotState,
        rows: &[ServingFloatRow],
        generations: &GenerationStamp,
    ) -> Result<(), SynapseKitError> {
        let mut bumped: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for (position, row) in rows {
            let model_id = position.model_id.as_str();
            let Some((payload, model_version)) = row.as_ref()
                .filter(|(payload, _)| payload.kind == VectorKind::Float32) else {
                Self::drop_float_lane_locked(state, model_id);
                continue;
            };
            let generation = generations.get(model_id).copied().unwrap_or(0);
            if (state.float_indices.contains_key(model_id)
                && state.float_index_generations.get(model_id) != Some(&generation))
                || state.hnsw_indices.get(model_id).is_some_and(|graph| graph.generation() != generation) {
                Self::drop_float_lane_locked(state, model_id);
            }
            if bumped.insert(model_id) {
                Self::bump_hnsw_membership(state, model_id);
            }
            if let Some(model_index) = state.float_indices.get_mut(model_id) {
                let key = VectorRecordKey::new(
                    position.item_id.clone(), position.vector_index, position.model_id.clone(), model_version.clone(),
                );
                let replaced = model_index.remove_position(&position.item_id, position.vector_index, model_id);
                model_index.add(key, payload.clone())?;
                if replaced == 0 {
                    *state.live_float_counts.entry(position.model_id.clone()).or_insert(0) += 1;
                }
            }
            if let Some(graph) = state.hnsw_indices.get_mut(model_id) {
                if let Ok(floats) = payload.as_f32_vec() {
                    if !graph.holds_live_vector(&position.item_id, &floats) {
                        graph.insert(position.item_id.clone(), position.model_id.clone(), floats);
                        state.hnsw_graph_dirty.insert(position.model_id.clone());
                    }
                }
            }
        }
        Ok(())
    }

    /// The committed serving rows at `positions`, in their order, read under
    /// the state lock held by the caller so no mirror lands between the read
    /// and the apply (SPEC B-13h mirror order), with the serving generation
    /// each model routes to. An undecodable row reads as `None`: neither lane
    /// serves it.
    pub(super) fn committed_serving_float_rows_locked(
        state: &mut HotState,
        row_store: &dyn RowStore,
        positions: &[VectorExactKey],
    ) -> Result<(Vec<ServingFloatRow>, GenerationStamp), SynapseKitError> {
        let mut generations = GenerationStamp::new();
        for position in positions {
            if !generations.contains_key(&position.model_id) {
                let (serving, _) = Self::generation_routing_locked(state, &position.model_id, row_store)?;
                generations.insert(position.model_id.clone(), serving);
            }
        }
        let mut committed: HashMap<VectorExactKey, (VectorPayload, String)> = HashMap::new();
        // Each address expands into three predicate terms; the chunk leaves
        // room below SQLite's expression-depth bound for the disjunction.
        for chunk in positions.chunks(PAYLOAD_QUERY_ID_CHUNK / 4) {
            let predicate = StoragePredicate::Or(chunk.iter()
                .map(|pos| row_predicate(&pos.item_id, pos.vector_index, &pos.model_id)).collect());
            let rows = row_store.query("vectors", Some(&predicate), &[], None, None)
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            for row in rows {
                let Ok((position, generation)) = Self::commit_address(&row.values) else { continue };
                if generations.get(&position.model_id) != Some(&generation) { continue; }
                let (Ok(payload), Some(TypedValue::Text(version))) = (decode_payload(&row), row.get("model_version"))
                else { continue };
                committed.insert(position, (payload, version.clone()));
            }
        }
        let rows = positions.iter().map(|position| (position.clone(), committed.remove(position))).collect();
        Ok((rows, generations))
    }
}

//! `VectorStore`: persisting and reading HNSW graph rows.

use super::*;

impl VectorStore {
    // MARK: - HNSW persistence (hnsw_graph table)

    /// Persist the HNSW graph for one modelID partition to the `hnsw_graph` table.
    ///
    /// Serialises the in-memory `HNSWIndex` via `graph_rows()`, then executes a
    /// delete-then-insert transaction for this partition's rows. The delete removes
    /// any previously persisted rows; the insert writes the current compact graph.
    /// If no graph is active for `model_id`, this is a no-op.
    ///
    /// Called by `rebuild_hnsw_index_attempt` (rebuild), `compact_hnsw_tombstones`
    /// (BETA compact), and `flush()` for partitions grown by
    /// encode-path inserts or reconciled loads (SPEC B-13h).
    /// Must NOT be called with the state mutex held (I/O outside the lock).
    pub(super) fn persist_hnsw_graph(&self, model_id: &str) -> Result<(), SynapseKitError> {
        // 1. Serialise the graph rows with the mutex held; release before I/O.
        let rows: Vec<GraphRow> = {
            let state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            match state.hnsw_indices.get(model_id) {
                Some(hnsw) => hnsw.graph_rows(),
                None => return Ok(()), // nothing to persist
            }
        };

        // 2. Delete existing rows for this partition, then insert the fresh set.
        with_transaction(
            self.storage.as_ref(),
            IsolationLevel::Serializable,
            |txn| {
                let row_store = txn.row_store();
                row_store.delete(
                    "hnsw_graph",
                    &StoragePredicate::Eq(
                        Column::new("hnsw_graph", "model_id"),
                        TypedValue::Text(model_id.to_string()),
                    ),
                )
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

                for row in &rows {
                    let mut values = BTreeMap::new();
                    values.insert("model_id".to_string(), TypedValue::Text(model_id.to_string()));
                    values.insert("node_idx".to_string(), TypedValue::Int(row.node_idx as i64));
                    values.insert("node_id".to_string(), TypedValue::Text(row.node_id.clone()));
                    values.insert("layer".to_string(), TypedValue::Int(row.layer as i64));
                    values.insert("neighbours".to_string(), TypedValue::Blob(row.neighbours_blob.clone()));
                    // generation: emitted from HNSWIndex.graph_rows() as self.generation,
                    // which was stamped by set_generation(serving_gen) in
                    // rebuild_hnsw_index_attempt.
                    values.insert("generation".to_string(), TypedValue::Int(row.generation));
                    row_store.insert("hnsw_graph", values)
                        .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                }
                Ok(())
            },
            |e| SynapseKitError::StoreUnavailable(e.to_string()),
        )
    }

    /// Query the `hnsw_graph` table for one modelID partition's rows.
    ///
    /// Returns a Vec of `GraphRow` in storage order (no sort guarantee). Returns
    /// an empty Vec if the table has no rows for `model_id`.
    pub(super) fn query_hnsw_graph_rows(&self, model_id: &str) -> Result<Vec<GraphRow>, SynapseKitError> {
        let rows = self.storage.row_store()
            .query(
                "hnsw_graph",
                Some(&StoragePredicate::Eq(
                    Column::new("hnsw_graph", "model_id"),
                    TypedValue::Text(model_id.to_string()),
                )),
                &[],
                None,
                None,
            )
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

        // Persisted hnsw_graph rows are UNTRUSTED input.
        // Every INTEGER is converted with a checked cast and bounds-tested
        // BEFORE it can size an allocation downstream.
        //
        // One invalid row abandons the WHOLE graph load: this
        // mirrors the engine's own policy — `load_from_graph_rows` rejects on
        // the first bad row — so both layers agree. Partial topology from
        // corrupt state is worse than a clean exact-scan fallback until a swap of
        // the model builds a fresh graph.
        let mut graph_rows = Vec::with_capacity(rows.len());
        for row in rows {
            // node_idx: compact array index — must fit i32 and be ≥ 0.
            // A plain `as i32` would silently wrap out-of-range values.
            let node_idx = match row.get("node_idx") {
                Some(TypedValue::Int(v)) => match i32::try_from(*v) {
                    Ok(v) if v >= 0 => v,
                    _ => return Ok(Vec::new()),
                },
                _ => return Ok(Vec::new()),
            };
            let node_id = match row.get("node_id") {
                Some(TypedValue::Text(s)) => s.clone(),
                _ => return Ok(Vec::new()),
            };
            // layer: sizes the per-node layer allocation — must be ≥ 0 and
            // within the level-generation cap. A plain `as usize` would turn
            // a negative i64 into a huge allocation count.
            let layer = match row.get("layer") {
                Some(TypedValue::Int(v)) => match usize::try_from(*v) {
                    Ok(l) if l <= HNSW_MAX_PERSISTED_LAYER => l,
                    _ => return Ok(Vec::new()),
                },
                _ => return Ok(Vec::new()),
            };
            // neighbours: packed LE i32 — must be whole i32s and within the
            // per-layer fan-out cap (layer 0 persists at most M0 neighbours).
            let neighbours_blob = match row.get("neighbours") {
                Some(TypedValue::Blob(b))
                    if b.len() % 4 == 0 && b.len() <= HNSW_M0 * 4 =>
                {
                    b.clone()
                }
                _ => return Ok(Vec::new()),
            };
            // Rows written before the generation column existed default to 0.
            let generation = match row.get("generation") {
                Some(TypedValue::Int(v)) => *v,
                _ => 0,
            };
            graph_rows.push(GraphRow { node_idx, node_id, layer, neighbours_blob, generation });
        }
        Ok(graph_rows)
    }
}

//! `VectorStore`: mirroring committed rows into resident state.

use super::*;

impl VectorStore {
    /// Drop `model_id`'s float lane: the exact float index, the HNSW graph,
    /// the live float count and the graph's dirty flag, with the membership
    /// bump every drop carries (SPEC B-13h install guard), so a rebuild,
    /// load or exact build that read the table before the drop abandons its
    /// install. The next float query rebuilds the index from the table and
    /// a qualifying query reloads the persisted topology. The dirty flag
    /// goes with the graph: a dirty partition with no graph would make
    /// `flush()` delete the still-serviceable persisted rows.
    pub(super) fn drop_float_lane_locked(state: &mut HotState, model_id: &str) {
        Self::bump_hnsw_membership(state, model_id);
        state.float_indices.remove(model_id);
        state.hnsw_indices.remove(model_id);
        state.live_float_counts.remove(model_id);
        state.hnsw_graph_dirty.remove(model_id);
    }

    /// The serving-generation row at `(item_id, vector_index, model_id)` as
    /// the table holds it now: its payload, model version and selected generation,
    /// or `None` when
    /// there is no such row or it does not decode (neither lane serves an
    /// undecodable row). Read under the state lock by the single-row mirror,
    /// so the mirror applies the row the table holds rather than the payload
    /// its own write carried (SPEC B-13h mirror order).
    pub(super) fn serving_row_locked(
        state: &mut HotState,
        row_store: &dyn persistence_kit::RowStore,
        item_id: &str,
        vector_index: u32,
        model_id: &str,
    ) -> Result<Option<(VectorPayload, String, i64)>, SynapseKitError> {
        let (serving, _) = Self::generation_routing_locked(state, model_id, row_store)?;
        let predicate = StoragePredicate::all(vec![
            StoragePredicate::Eq(Column::new("vectors", "item_id"), TypedValue::Text(item_id.to_string())),
            StoragePredicate::Eq(Column::new("vectors", "vector_index"), TypedValue::Int(vector_index as i64)),
            StoragePredicate::Eq(Column::new("vectors", "model_id"), TypedValue::Text(model_id.to_string())),
            StoragePredicate::Eq(Column::new("vectors", "generation"), TypedValue::Int(serving)),
        ]);
        let rows = row_store
            .query("vectors", Some(&predicate), &[], Some(1), None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        let Some(row) = rows.first() else { return Ok(None) };
        let Ok(payload) = decode_payload(row) else { return Ok(None) };
        let model_version = match row.get("model_version") {
            Some(TypedValue::Text(v)) => v.clone(),
            _ => return Ok(None),
        };
        Ok(Some((payload, model_version, serving)))
    }

    /// Mirror the committed serving row at `(item_id, vector_index,
    /// model_id)` into the resident lanes, with the state lock held by the
    /// caller from the row read to the last lane mutation (SPEC B-13h).
    ///
    /// The row is read back from the table rather than taken from the write
    /// that committed it: two writes to one key can commit A then B and
    /// reach this section B then A, and each mirror then applies B, the row
    /// the table holds (mirror order). The lock makes the read and
    /// the apply one step, so no other mirror lands between them.
    ///
    /// A float32 row is added only to lanes stamped with the generation read
    /// with that row; a mismatched exact index or graph drops the whole lane.
    /// Matching resident lanes receive the row with the membership bump the
    /// install guard needs, whether or not both are present. Every prior exact
    /// slot at the position is retired first. Any other row, or none, drops the model's float
    /// lane with its bump, so no float the key held keeps serving it. A
    /// binary row is mirrored into the resident array and both indexes; any
    /// other row, or none, retires the position's binary slots, so no engram
    /// the key held keeps serving it (change of kind).
    pub(super) fn mirror_committed_row_locked(
        &self,
        state: &mut HotState,
        item_id: &str,
        vector_index: u32,
        model_id: &str,
    ) -> Result<(), SynapseKitError> {
        let row_store = self.storage.row_store();
        let row = Self::serving_row_locked(state, row_store.as_ref(), item_id, vector_index, model_id)?;

        // Float half: the shared serving float-lane apply (lane generation,
        // install-guard bump, exact index and graph, change of kind).
        let generations = row.as_ref()
            .map(|(_, _, generation)| GenerationStamp::from([(model_id.to_string(), *generation)]))
            .unwrap_or_default();
        let position = VectorExactKey::new(item_id.to_string(), vector_index, model_id.to_string());
        let float_row = row.as_ref().map(|(payload, model_version, _)| (payload.clone(), model_version.clone()));
        Self::apply_serving_float_rows_locked(state, &[(position, float_row)], &generations)?;

        match row {
            Some((payload, model_version, _)) if payload.kind == VectorKind::Binary => {
                let key = VectorRecordKey::new(
                    item_id.to_string(),
                    vector_index,
                    model_id.to_string(),
                    model_version,
                );
                self.mirror_binary_write_behind_locked(state, vec![(key, payload.bytes)])
            }
            _ => Self::retire_binary_positions_locked(
                state,
                &[VectorExactKey::new(item_id.to_string(), vector_index, model_id.to_string())],
            ),
        }
    }

    /// A 256-bit binary payload over the 32 wire bytes of one fingerprint.
    pub(super) fn binary_payload(bytes: &[u8]) -> VectorPayload {
        VectorPayload { kind: VectorKind::Binary, dim: 256, bytes: bytes.to_vec(), scale: None }
    }
}

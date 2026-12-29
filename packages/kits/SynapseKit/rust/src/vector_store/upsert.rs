//! `VectorStore`: `add_vector` and the single-row upsert.

use super::*;

impl VectorStore {
    // -----------------------------------------------------------------------
    // Convenience API — binary Engram path (single-vector, vector_index=0)
    // -----------------------------------------------------------------------

    /// Insert or update the binary Engram vector for `(item_id, 0, model_id)`.
    ///
    /// Keeps the resident hot-path array in sync with the table write.
    ///
    /// Telemetry: emits `synapsekit.index.insert_latency_ms` when monitoring
    /// is enabled. Emitted at the operation boundary.
    pub fn add_vector(
        &self,
        item_id: &str,
        engram: &Engram,
        model_id: &str,
        model_version: &str,
        filed_at_ms: i64,
    ) -> Result<(), SynapseKitError> {
        let payload = VectorPayload::from_engram(engram);
        self.add_payload(item_id, 0, &payload, model_id, model_version, filed_at_ms)
    }

    /// Upsert one `vectors` table row under the model's current write
    /// generation (shadow while a rebuild is 'building', serving otherwise).
    ///
    /// Returns true when the row was written under a shadow generation, in
    /// which case the caller must leave the resident structures alone.
    /// `rows` is where the row is written: a transaction block's
    /// `txn.row_store()` when the row is part of a caller's block, so it is in
    /// that transaction on every backend (PERSISTENCEKIT_SPEC B-2a); `None` =
    /// this store's own row store.
    pub(super) fn upsert_vector_row(
        &self,
        item_id: &str,
        vector_index: u32,
        payload: &VectorPayload,
        model_id: &str,
        model_version: &str,
        filed_at_ms: i64,
        rows: Option<&Arc<dyn RowStore>>,
    ) -> Result<bool, SynapseKitError> {
        let row_store = rows.map_or_else(|| self.storage.row_store(), Arc::clone);
        let id = Uuid::new_v4();

        // Shadow-swap write routing: determine which generation this write belongs to
        // and whether it is a shadow write (bypasses all resident structures).
        // The registry is read under the lock only on the model's first routing
        // after open; later writes answer from the caches.
        let (write_gen, is_shadow_write) = {
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            let (serving, shadow) =
                Self::generation_routing_locked(&mut state, model_id, row_store.as_ref())?;
            match shadow {
                Some(sg) => {
                    Self::stage_shadow_payload_locked(&mut state, model_id, sg, id, payload.bytes.len())?;
                    (sg, true)
                }
                None => (serving, false),
            }
        };
        if is_shadow_write && rows.is_some() { self.ensure_commit_observer()?; }
        #[cfg(test)]
        self.run_write_mirror_interleave(WriteMirrorSite::Routed)?;

        let mut values = BTreeMap::new();
        values.insert("id".to_string(), TypedValue::Uuid(id));
        values.insert("item_id".to_string(), TypedValue::Text(item_id.to_string()));
        values.insert("vector_index".to_string(), TypedValue::Int(vector_index as i64));
        values.insert("model_id".to_string(), TypedValue::Text(model_id.to_string()));
        values.insert("model_version".to_string(), TypedValue::Text(model_version.to_string()));
        values.insert("kind".to_string(), TypedValue::Int(payload.kind.raw()));
        values.insert("dim".to_string(), TypedValue::Int(payload.dim as i64));
        values.insert("payload".to_string(), TypedValue::Blob(payload.bytes.clone()));
        match payload.scale {
            Some(s) => {
                values.insert("scale".to_string(), TypedValue::Float(s as f64));
            }
            None => {
                values.insert("scale".to_string(), TypedValue::Null);
            }
        }
        values.insert("filed_at".to_string(), TypedValue::Timestamp(filed_at_ms));
        // generation: shadow writes land tagged with shadow_gen, serving writes with serving_gen.
        values.insert("generation".to_string(), TypedValue::Int(write_gen));

        row_store
            .upsert(
                "vectors",
                values,
                &[
                    "item_id".to_string(),
                    "vector_index".to_string(),
                    "model_id".to_string(),
                    // Conflict columns include generation:
                    // a shadow row and a serving row for the same item coexist with different
                    // generation values. Without generation in the conflict set, the shadow
                    // write would clobber the serving row.
                    "generation".to_string(),
                ],
            )
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

        if is_shadow_write && rows.is_none() {
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            Self::commit_shadow_payload_locked(&mut state, model_id, write_gen, id);
        }
        Ok(is_shadow_write)
    }
}

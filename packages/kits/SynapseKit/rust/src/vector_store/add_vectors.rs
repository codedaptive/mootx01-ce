//! `VectorStore`: the binary batch write `add_vectors`.

use super::*;

impl VectorStore {
    /// Upsert a batch of binary (Engram) vectors in one call.
    ///
    /// Writes the same `vectors` rows, at the same keys, as calling
    /// `add_vector` once per element (vector_index 0, upsert on
    /// (item_id, vector_index, model_id, generation)); the resident array and
    /// both indexes are updated once for the whole batch instead of once per
    /// element, so the per-write fixed costs (index coherence check, live-key
    /// lookup, resident-array append) are paid once. Within a batch a
    /// repeated item_id keeps the LAST engram, as the sequential calls would.
    ///
    /// Shadow-generation rows land in the table only, exactly as
    /// `add_payload`. A batch with a serving row drops `model_id`'s float
    /// lane, with its membership bump, so no float an engram replaced keeps
    /// serving the key (SPEC B-13h change of kind).
    ///
    /// Telemetry: emits `synapsekit.index.batch_insert_latency_ms` when
    /// monitoring is enabled.
    pub fn add_vectors(
        &self,
        items: &[(String, Engram)],
        model_id: &str,
        model_version: &str,
        filed_at_ms: i64,
    ) -> Result<(), SynapseKitError> {
        if items.is_empty() {
            return Ok(());
        }
        let _permit = self.admission.ordinary()?;
        let _mutation = self.begin_durable_mutation()?;
        let start = std::time::Instant::now();

        let mut resident: Vec<(VectorRecordKey, Vec<u8>)> = Vec::with_capacity(items.len());
        for (item_id, engram) in items {
            let payload = VectorPayload::from_engram(engram);
            let is_shadow = self.upsert_vector_row(
                item_id, 0, &payload, model_id, model_version, filed_at_ms, None,
            )?;
            // Shadow rows are table-only; resident structures serve the
            // serving generation.
            if is_shadow {
                continue;
            }
            resident.push((
                VectorRecordKey::new(item_id.clone(), 0, model_id.to_string(), model_version.to_string()),
                payload.bytes,
            ));
        }
        if !resident.is_empty() {
            self.ensure_commit_observer()?;
            let mut state = self.state.lock().map_err(|_| {
                SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
            })?;
            self.mirror_binary_write_behind_locked(&mut state, resident)?;
            // An engram that replaced a float at its key leaves no float of
            // the model serving it (SPEC B-13h change of kind).
            Self::drop_float_lane_locked(&mut state, model_id);
        }

        let batch_size = items.len();
        report!({
            use std::time::{SystemTime, UNIX_EPOCH};
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            let mut tags = std::collections::HashMap::new();
            tags.insert("kit".to_string(), "SynapseKit".to_string());
            tags.insert("batch_size".to_string(), batch_size.to_string());
            StatSample::metric(
                "synapsekit.index.batch_insert_latency_ms".to_string(),
                elapsed_ms,
                tags,
                ts,
            )
        });
        Ok(())
    }
}

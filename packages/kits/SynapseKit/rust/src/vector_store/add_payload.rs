//! `VectorStore`: the single typed-payload write `add_payload`.

use super::*;

impl VectorStore {
    /// General write path: insert or update a typed payload at the
    /// `(item_id, vector_index, model_id)` position.
    ///
    /// For binary payloads: writes the row AND mirrors the vector into the
    /// resident array, updating the binary index incrementally. For float32
    /// payloads: writes the row, mirrors into the per-model
    /// `FloatBruteForceIndex` when that index is built, and inserts into the
    /// model's resident HNSW graph whether or not the float index is built
    /// (SPEC § 5, B-13h: graph membership follows every write). Other kinds
    /// (e.g. int8) are not mirrored into either lane.
    ///
    /// The mirror applies the serving row the table holds at the position
    /// once the write has committed, read back under the state lock, not
    /// the payload this call carried: when two writes to one key commit A
    /// then B, the resident lanes serve B whichever mirror runs last (SPEC
    /// B-13h mirror order). A write that changes the kind at the position
    /// leaves nothing of the old kind serving it: a non-float row drops the
    /// model's float index and HNSW graph with a membership bump, and a
    /// non-binary row retires the position's resident binary slots (SPEC
    /// B-13h change of kind).
    ///
    /// Sidecar persistence is WRITE-BEHIND: the in-memory resident
    /// array is updated immediately but the `.vec` sidecar is marked dirty,
    /// not rewritten, per call. Call `flush()` at a quiesce point to persist;
    /// crash safety is preserved because the `vectors` table is the durable
    /// source (a stale sidecar is rebuilt from the table on the next open).
    /// For importing many vectors at once, prefer `add_payloads`, which bounds
    /// both sidecar writes and index builds to O(batches).
    ///
    /// Int8 payloads (the ratified symmetric per-vector quantisation,
    /// SYNAPSEKIT_SPEC §I-4a; span-row layout §I-4b) are table-only: they never enter the resident
    /// Hamming array, a float index or an HNSW graph.
    ///
    /// Telemetry: emits `synapsekit.index.insert_latency_ms` when monitoring
    /// is enabled. Emitted at the operation boundary.
    ///
    /// Errors: `NonFiniteVector` when the payload carries a NaN or infinite
    /// float (SPEC B-13g), before any row is written.
    pub fn add_payload(
        &self,
        item_id: &str,
        vector_index: u32,
        payload: &VectorPayload,
        model_id: &str,
        model_version: &str,
        filed_at_ms: i64,
    ) -> Result<(), SynapseKitError> {
        // Finite floats only (SPEC B-13g): refuse before any row is written.
        payload.require_finite(|| format!("add_payload({item_id}, {vector_index})"))?;
        let _permit = self.admission.ordinary()?;
        let _mutation = self.begin_durable_mutation()?;
        let start = std::time::Instant::now();

        let is_shadow_write = self.upsert_vector_row(
            item_id, vector_index, payload, model_id, model_version, filed_at_ms, None,
        )?;

        // Shadow writes bypass ALL resident structures. The serving generation's
        // resident arrays remain coherent; shadow rows are not surfaced until publish.
        if is_shadow_write {
            // Record telemetry but skip resident-array mutation.
            report!({
                use std::time::{SystemTime, UNIX_EPOCH};
                let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
                let ts = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs_f64())
                    .unwrap_or(0.0);
                let mut tags = std::collections::HashMap::new();
                tags.insert("kit".to_string(), "SynapseKit".to_string());
                tags.insert("model_id".to_string(), model_id.to_string());
                tags.insert("shadow".to_string(), "true".to_string());
                StatSample::metric("synapsekit.index.insert_latency_ms".to_string(), elapsed_ms, tags, ts)
            });
            return Ok(());
        }
        #[cfg(test)]
        self.run_write_mirror_interleave(WriteMirrorSite::Committed)?;

        // Mirror the committed row into the resident lanes. The row is read
        // back under the state lock rather than taken from `payload`, so two
        // writes to this key that reach the lock out of commit order both
        // leave the row the table holds (SPEC B-13h mirror order),
        // and a write that changed the kind at the key retires the old
        // kind's resident entry (change of kind). Only binary rows
        // enter the resident Hamming array (I-7 absolute: Hamming is
        // integer-only); int8 and container rows are table-only.
        self.ensure_commit_observer()?;
        {
            let mut state = self.state.lock().map_err(|_| {
                SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
            })?;
            self.mirror_committed_row_locked(&mut state, item_id, vector_index, model_id)?;
        }

        let model_id_owned = model_id.to_string();
        report!({
            use std::time::{SystemTime, UNIX_EPOCH};
            let elapsed_ms = start.elapsed().as_secs_f64() * 1000.0;
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            let mut tags = std::collections::HashMap::new();
            tags.insert("kit".to_string(), "SynapseKit".to_string());
            tags.insert("model_id".to_string(), model_id_owned.clone());
            StatSample::metric(
                "synapsekit.index.insert_latency_ms".to_string(),
                elapsed_ms,
                tags,
                ts,
            )
        });

        Ok(())
    }
}

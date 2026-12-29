//! `VectorStore`: binary nearest-neighbour search.

use super::*;

impl VectorStore {
    // -----------------------------------------------------------------------
    // Search — resident hot-path (no per-query table fetch)
    // -----------------------------------------------------------------------

    /// k-nearest-neighbours by Hamming distance, using the resident
    /// packed array — no per-query SQLite fetch.
    ///
    /// On the first call, `ensure_index_built` populates `BruteForceIndex`
    /// from the .vec sidecar (one OS read, amortised) or from a single
    /// full-table read (amortised: paid once per process lifetime). Subsequent
    /// calls scan the in-memory packed array — O(N × stride) bytes walked,
    /// not O(N) SQLite row fetches + per-row decode.
    ///
    /// All Hamming arithmetic routes through BruteForceIndex →
    /// EngramLib → SubstrateKernel (I-7 absolute).
    ///
    /// Returns up to `k` matches sorted by (distance ASC, vec_hash ASC, key ASC),
    /// where the key is the full `VectorRecordKey` (item_id first) — the
    /// universal tie-break rule (SPEC B-6).
    ///
    /// Telemetry: emits `synapsekit.search.latency_ms` and
    /// `synapsekit.search.result_count` when monitoring is enabled.
    pub fn find_nearest(
        &self,
        probe: &Engram,
        model_id: &str,
        k: usize,
    ) -> Result<Vec<VectorMatch>, SynapseKitError> {
        self.find_nearest_with_metric(probe, model_id, k, DenseMetric::HAMMING)
    }

    /// `find_nearest` with an explicit binary metric. Jaccard
    /// always serves from the brute-force engine — MIH's band structure is
    /// Hamming-specific.
    pub fn find_nearest_with_metric(
        &self,
        probe: &Engram,
        model_id: &str,
        k: usize,
        metric: DenseMetric,
    ) -> Result<Vec<VectorMatch>, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        self.apply_commit_notifications(true)?;
        if k == 0 {
            return Ok(Vec::new());
        }
        // Subscribe only: a read deletes nothing, so it needs no address inventory,
        // and with a current sidecar it scans no `vectors` row.
        self.ensure_commit_subscription()?;
        let start = std::time::Instant::now();

        // Populate the resident index on first call (amortised, not per-query).
        let mut state = self.state.lock().map_err(|_| {
            SynapseKitError::StoreUnavailable("VectorStore: index mutex poisoned".into())
        })?;
        self.ensure_index_built_locked(&mut state)?;

        // Convert Engram probe to the typed payload BruteForceIndex expects.
        let probe_payload = VectorPayload::from_engram(probe);

        // Restrict the scan to this model's runs: the index walks only the slots
        // that hold this model.
        let filter = MetadataFilter {
            model_id: Some(model_id.to_string()),
            model_version: None,
        };

        // Delegate all Hamming arithmetic to the active index (I-7).
        // Both indexes are EXACT and produce bit-identical results.
        let hits = if state.is_mih_active && metric != DenseMetric::JACCARD {
            state.mih_index.search(&probe_payload, metric, k, Some(&filter))?
        } else {
            state.brute_force_index.search(&probe_payload, metric, k, Some(&filter))?
        };

        // Map DenseHit → VectorMatch. BruteForceIndex already enforces
        // (distance ASC, vec_hash ASC, key ASC) per the oracle contract (SPEC B-6).
        // The state lock binds the hits to the pair's build stamp, including
        // rows read during an open flip. A generation-cache refresh must not
        // retag rows served by a pair built under another selection.
        let serving_gen_for_binary = state.binary_pair_generations.get(model_id).copied().unwrap_or(0);
        let result: Vec<VectorMatch> = hits
            .into_iter()
            .map(|h| {
                // Jaccard: raw_distance holds the f32 distance in
                // order-preserving form; decode it and map it onto the 0..=256
                // integer scale (Hamming's range) so
                // shared consumers keep working, and carry the exact
                // similarity in `score`.
                if let Some(jd) = h.jaccard_distance() {
                    VectorMatch {
                        item_id: h.key.item_id.clone(),
                        distance: (jd * 256.0).round() as i32,
                        model_id: model_id.to_string(),
                        generation: serving_gen_for_binary,
                        score: Some(1.0 - jd),
                    }
                } else {
                    VectorMatch {
                        item_id: h.key.item_id.clone(),
                        distance: h.raw_distance,
                        model_id: model_id.to_string(),
                        generation: serving_gen_for_binary,
                        score: None,
                    }
                }
            })
            .collect();

        let result_count = result.len();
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
            StatSample::metric("synapsekit.search.latency_ms".to_string(), elapsed_ms, tags.clone(), ts)
        });
        report!({
            use std::time::{SystemTime, UNIX_EPOCH};
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs_f64())
                .unwrap_or(0.0);
            let mut tags = std::collections::HashMap::new();
            tags.insert("kit".to_string(), "SynapseKit".to_string());
            tags.insert("model_id".to_string(), model_id_owned.clone());
            StatSample::metric("synapsekit.search.result_count".to_string(), result_count as f64, tags, ts)
        });

        Ok(result)
    }
}

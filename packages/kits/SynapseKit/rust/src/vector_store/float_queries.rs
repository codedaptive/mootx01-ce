//! `VectorStore`: filtered and farthest float search.

use super::*;

impl VectorStore {
    /// Exact scoped float search. Admission occurs before decoding/scoring and
    /// top-k, so a nearer excluded row cannot consume an authorized row's slot.
    /// The ordinary unscoped RAM/HNSW path remains unchanged.
    pub fn find_nearest_float_accepting(
        &self,
        probe: &[f32],
        model_id: &str,
        k: usize,
        metric: FloatMetric,
        accepting_item_id: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<VectorMatch>, SynapseKitError> {
        if k == 0 || probe.is_empty() { return Ok(Vec::new()); }
        let _permit = self.admission.ordinary()?;
        let (serving_generation, scored) = self.float_scan_from_table(
            probe, model_id, k, true, metric, Some(accepting_item_id))?;
        Ok(scored.into_iter().map(|(dist, item_id)| VectorMatch {
            item_id, distance: (dist * 10_000.0).round() as i32,
            model_id: model_id.to_string(), generation: serving_generation, score: None,
        }).collect())
    }

    /// k-FARTHEST neighbours over the float32 vectors using the selected metric —
    /// the most DISSIMILAR rows first (anti-similarity retrieval).
    ///
    /// Like `find_nearest_float`, this uses a lazy per-model index, the
    /// resident-memory ledger admission gate, model_id partition scope (spec I-4),
    /// and VectorMatch quantisation. It ranks by largest distance first via
    /// `FloatBruteForceIndex::search_farthest` or a serving-row table scan.
    /// It is NOT a negated nearest-list: the farthest rows are not in the nearest
    /// top-K, so the index orders by the opposite end. No new distance math.
    ///
    /// When the admission gate refuses the index build the query falls back to
    /// `float_scan_from_table`, returning correct results without allocating the
    /// refused index.
    ///
    /// Determinism: like `find_nearest_float`, the float lane is reproducible-
    /// within-config, NOT four-way bit-identical (SPEC B-13).
    ///
    /// Returns up to `k` matches, FARTHEST (most dissimilar) first. Empty if
    /// `k` is 0, the probe is empty, or no float rows exist for the model.
    ///
    /// Identical to `find_nearest_float` except it ranks FARTHEST first (most
    /// dissimilar). HNSW is not used regardless of threshold — HNSW is a
    /// nearest-only structure; anti-similarity requires a full scan.
    ///
    /// The `metric` parameter selects the distance function. Pass
    /// `FloatMetric::Cosine` for cosine ranking. The exact lane serves only at
    /// its stamped generation and matches carry that generation. A missing or
    /// stale lane is rebuilt when admitted; when no lane at the serving
    /// generation can answer, the query falls through to the serving-row table
    /// scan.
    pub fn find_farthest_float(
        &self,
        probe: &[f32],
        model_id: &str,
        k: usize,
        metric: FloatMetric,
    ) -> Result<Vec<VectorMatch>, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        self.apply_commit_notifications(true)?;
        if k == 0 || probe.is_empty() {
            return Ok(Vec::new());
        }
        if self.storage.configuration().residency_hint == ResidencyHint::RamResident {
            self.ensure_commit_observer()?;
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            let built = self.ensure_float_index_built_locked(&mut state, model_id)?;
            if built {
                let probe_payload = VectorPayload::from_f32(probe);
                let (serving_gen, _) = Self::generation_routing_locked(
                    &mut state, model_id, self.storage.row_store().as_ref())?;
                // Check the fetch stamp and search under one lock section;
                // missing or mismatched lanes fall through to the table scan.
                if let Some(index) = state.float_indices.get(model_id).filter(|_|
                    state.float_index_generations.get(model_id).copied() == Some(serving_gen)) {
                    let hits = index.search_farthest(&probe_payload, DenseMetric::Float(metric), k, None)?;
                    return Ok(hits.into_iter().map(|h| VectorMatch {
                        // Decode and round exactly as the table scan does.
                        distance: (crate::engine::hit::DenseHit::decode_float_distance(h.raw_distance)
                            * 10_000.0).round() as i32,
                        item_id: h.key.item_id,
                        model_id: model_id.to_string(),
                        generation: serving_gen,
                        score: None,
                    }).collect());
                }
            }
            // ensure_float_index_built_locked returned false: no float rows exist
            // for this model, admission was refused because the ledger refused
            // the projected charge, or a publish flip
            // is open. All three fall through to the table scan below, which
            // answers the query correctly.
        }
        // Reached for a diskBacked estate, for a ramResident estate with no rows yet,
        // for a ramResident estate whose float index was refused admission, and
        // while a publish flip is open.
        // The table scan reads serving-generation rows only and returns that
        // generation, which every match reports.
        let (serving_gen, scored) = self.float_scan_from_table(probe, model_id, k, false, metric, None)?;
        Ok(scored.into_iter().map(|(dist, item_id)| VectorMatch {
            item_id,
            distance: (dist * 10_000.0).round() as i32,
            model_id: model_id.to_string(),
            generation: serving_gen,
            score: None,
        }).collect())
    }
}

// Over 150 lines: one function with its doc comment (find_nearest_float, 155 lines); splitting it would change logic.
//! `VectorStore`: float nearest-neighbour search.

use super::*;

impl VectorStore {
    /// k-nearest-neighbours over the float32 vectors by cosine
    /// distance, using the in-house `FloatBruteForceIndex` — the production
    /// exact path.
    ///
    /// On the first call (or after a process restart) the float index is
    /// built once from the float32 rows in the `vectors` table; subsequent
    /// calls scan the resident float array. The scan restricts to
    /// `model_id`'s partition (spec I-4: cross-model comparisons forbidden).
    ///
    /// Cosine is the float lane's ranking metric: it is scale-invariant, so
    /// the answer-vs-question-echo case ranks correctly. Results are sorted by
    /// cosine distance ascending, equal distances by (vec_hash ASC, key ASC)
    /// on both the resident `FloatBruteForceIndex` path and the table-scan
    /// fallback.
    ///
    /// Determinism: the float lane is reproducible-within-config, NOT
    /// four-way bit-identical (SPEC B-13). Rank order is stable across
    /// languages on shared fixtures; raw cosine values are not asserted
    /// bit-identical.
    ///
    /// Returns up to `k` matches, nearest first. Empty if `k` is 0, the
    /// probe is empty, or no float rows exist.
    ///
    /// Dispatch by `residencyHint`:
    /// - `RamResident` (default): builds a `FloatBruteForceIndex` per modelID on
    ///   first call, subject to a charge on the process-wide
    ///   `ResidentMemoryLedger`. If admitted, the index is cached in heap and
    ///   served from there. If the ledger refuses the charge, the build is
    ///   refused and the query falls back to
    ///   `float_scan_from_table` — correct results, no allocation of the refused
    ///   index. Also falls back when the index is absent (evicted or no float rows).
    /// - `DiskBacked`: always scans the `vectors` table directly via
    ///   `float_scan_from_table`. The OS page cache manages RAM residency.
    ///
    /// Both paths compute the same cosine distance formula; results are
    /// reproducible-within-config but not four-way bit-identical (SPEC B-13).
    ///
    /// The ramResident exact index and the diskBacked table scan score the
    /// requested `metric`; the HNSW graph serves cosine requests only, so an L2
    /// or dot request above the HNSW threshold takes the exact index (SPEC
    /// B-13d). Callers that do not need metric selection pass
    /// `FloatMetric::Cosine`. Each resident lane is checked against the current
    /// serving selection at use, and every match reports that lane's generation.
    /// A missing or stale exact lane is rebuilt when admitted; when no lane at
    /// the serving generation can answer, the query falls through to the
    /// serving-row table scan.
    pub fn find_nearest_float(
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
                let live_count = state.live_float_counts.get(model_id).copied().unwrap_or(0);
                // The graph is built on cosine distance and answers COSINE
                // requests only: an L2 or dot request takes the exact index
                // below, which scores the requested metric, whatever the row
                // count (SPEC B-13d).
                if live_count >= self.hnsw_threshold && metric == FloatMetric::Cosine {
                    // HNSW path: route through the approximate NN index for this model.
                    // Farthest queries always use FloatBruteForceIndex (anti-similarity
                    // with HNSW requires a full-graph scan and provides no speed benefit).
                    if !state.hnsw_indices.contains_key(model_id) {
                        // Load the persisted topology and admit missing table rows (B-13h).
                        // Swaps and BETA bulk builds persist directly; flush persists graphs
                        // grown by the write mirror or a reconciled load. With no topology,
                        // the exact index answers until a swap builds the first graph —
                        // no inline bulk build on the query path.
                        // Drop the mutex before I/O to avoid holding it across table access.
                        drop(state);
                        self.load_hnsw_graph_if_present(model_id)?;
                        state = self.state.lock()
                            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                    }
                    // Generation check: a stale graph (gen ≠ serving)
                    // is treated as absent — fall through to load/exact scan.
                    // Record which generation answered this query.
                    let (serving_gen, _) = Self::generation_routing_locked(
                        &mut state, model_id, self.storage.row_store().as_ref())?;
                    let hnsw_result = if let Some(hnsw_index) = state.hnsw_indices.get(model_id) {
                        if hnsw_index.generation() == serving_gen {
                            let result = hnsw_index.search(probe, model_id, k);
                            Some((serving_gen, result))
                        } else {
                            // Generation mismatch — stale graph, fall through.
                            None
                        }
                    } else {
                        None
                    };
                    if let Some((serving_gen, result)) = hnsw_result {
                        state.last_served_graph_gen.insert(model_id.to_string(), serving_gen);
                        return result;
                    }
                    // No graph on disk yet: fall through to exact scan.
                }
                // Below threshold: use FloatBruteForceIndex (exact scan).
                let probe_payload = VectorPayload::from_f32(probe);
                let (serving_gen, _) = Self::generation_routing_locked(
                    &mut state, model_id, self.storage.row_store().as_ref())?;
                // The load released the lock, so check both residency and the
                // fetch stamp here. No lock release separates this check from
                // search; a missing or mismatched lane falls to the table scan.
                if let Some(index) = state.float_indices.get(model_id).filter(|_|
                    state.float_index_generations.get(model_id).copied() == Some(serving_gen)) {
                    // Wrap FloatMetric in DenseMetric::Float for the index API.
                    let hits = index.search(&probe_payload, DenseMetric::Float(metric), k, None)?;
                    // Record which generation answered. The float brute-force path is used
                    // when live_count < hnsw_threshold; the generation is recorded either way.
                    state.last_served_graph_gen.insert(model_id.to_string(), serving_gen);
                    return Ok(hits.into_iter().map(|h| VectorMatch {
                        // Decode the hit's order-preserving raw distance, then scale it
                        // to the VectorMatch × 10 000 integer, rounded like the table scan.
                        distance: (crate::engine::hit::DenseHit::decode_float_distance(h.raw_distance)
                            * 10_000.0).round() as i32,
                        item_id: h.key.item_id,
                        model_id: model_id.to_string(),
                        // Float index built from serving-generation rows only.
                        generation: serving_gen,
                        score: None,
                    }).collect());
                }
            }
            // ensure_float_index_built_locked returned false: no float rows exist
            // for this model, admission was refused because the ledger refused
            // the projected charge, or a publish flip
            // is open. All three fall through to the table scan below, which
            // answers the query correctly. So does a float index dropped while
            // the lock was released for the HNSW load.
        }
        // Reached for a diskBacked estate, for a ramResident estate with no rows yet,
        // for a ramResident estate whose float index was refused admission or
        // dropped while the lock was released for the HNSW load, and while a
        // publish flip is open.
        // The table scan reads serving-generation rows only and returns that
        // generation, which every match reports.
        let (serving_gen, scored) = self.float_scan_from_table(probe, model_id, k, true, metric, None)?;
        Ok(scored.into_iter().map(|(dist, item_id)| VectorMatch {
            item_id,
            distance: (dist * 10_000.0).round() as i32,
            model_id: model_id.to_string(),
            generation: serving_gen,
            score: None,
        }).collect())
    }
}

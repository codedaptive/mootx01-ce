// Over 150 lines: one function body (ensure_float_index_built_locked, 207 lines with its docs); splitting it would change logic.
//! `VectorStore`: building the exact float index on the query path.

use super::*;

impl VectorStore {
    /// Build the per-model `FloatBruteForceIndex` if not yet cached, subject to
    /// a charge on the store's `ResidentMemoryLedger`, the one cap shared by
    /// every store in the process (PERSISTENCEKIT_SPEC I-22a).
    ///
    /// Returns `Ok(true)` when a resident index matches the routed generation;
    /// a stale or unstamped resident lane is dropped before rebuilding.
    /// Returns `Ok(false)` in three cases:
    ///   1. No float rows exist for `model_id` — nothing to cache.
    ///   2. Admission refused: the ledger refused the projected footprint,
    ///      because with every other store's charges it would exceed the
    ///      ledger's cap. Nothing is charged. The query falls back to
    ///      `float_scan_from_table`, which returns correct results without
    ///      allocating the refused index.
    ///   3. A `publish_shadow_generation` flip is open, so the serving
    ///      generation the registry returns may not commit (see
    ///      `registry_flips_open`). The table scan answers the call; the next
    ///      call after the flip closes builds from committed state.
    ///
    /// Both callers fall through to `float_scan_from_table` on `Ok(false)`
    /// or when the lane's stamp fails their use-point check.
    ///
    /// # Admission gate placement
    ///
    /// The count-and-project check runs BEFORE `fetch_float_records`. Calling
    /// `fetch_float_records` materialises every payload in heap, which is the
    /// spike the admission gate exists to prevent. A post-fetch check would allocate
    /// the index and then decide to refuse — too late.
    ///
    /// # Install guard (SPEC B-13h)
    ///
    /// The state lock is held from generation routing through fetch and install,
    /// so the cached selection cannot move during the build. A write or delete
    /// can commit outside that lock; its resident half runs after the install,
    /// mirroring only a same-generation row or dropping the lane. The install
    /// checks the selection and stamps the index with its fetch generation.
    pub(super) fn ensure_float_index_built_locked(
        &self,
        state: &mut HotState,
        model_id: &str,
    ) -> Result<bool, SynapseKitError> {
        let (serving_gen, _) = Self::generation_routing_locked(
            state, model_id, self.storage.row_store().as_ref())?;
        if state.float_indices.contains_key(model_id) {
            if state.float_index_generations.get(model_id).copied() == Some(serving_gen) {
                return Ok(true);
            }
            Self::drop_float_lane_locked(state, model_id);
        }
        // An index built while a publish flip is open would hold the rows of a
        // generation that may roll back, and would keep serving them after the
        // rollback. The state lock is held for this whole call and the counter
        // only moves under it, so checking once here covers the build below.
        if state.registry_flips_open != 0 {
            return Ok(false);
        }
        // Counts, samples and the fetch use the single routed generation above.

        // ── Admission gate ────────────────────────────────────────────────────
        //
        // The projection is charged on the ledger before any payload is
        // fetched, whatever the ledger's cap: an Unbounded ledger admits every
        // charge, and the charge keeps the process total accurate if a host
        // lowers the cap later.
        let make_pred = || {
            StoragePredicate::all(vec![
                StoragePredicate::Eq(
                    Column::new("vectors", "kind"),
                    TypedValue::Int(VectorKind::Float32.raw()),
                ),
                StoragePredicate::Eq(
                    Column::new("vectors", "model_id"),
                    TypedValue::Text(model_id.to_string()),
                ),
                StoragePredicate::Eq(
                    Column::new("vectors", "generation"),
                    TypedValue::Int(serving_gen),
                ),
            ])
        };

        // Step 1: count rows without fetching payloads.
        let record_count = self.storage.row_store()
            .count("vectors", Some(&make_pred()))
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;

        if record_count == 0 {
            // No float rows — do NOT cache an empty index: a later ingest of
            // this model's first float row must be able to build a real index
            // on the next search.
            return Ok(false);
        }

        // Step 2: sample one row to learn the stride (dim * 4 bytes/float32).
        let dim_opt: Option<u64> = self.storage.row_store()
            .query("vectors", Some(&make_pred()), &[], Some(1), None)
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?
            .into_iter()
            .next()
            .and_then(|r| r.get("dim").cloned())
            .and_then(|v| match v { TypedValue::Int(n) => Some(n as u64), _ => None });

        let Some(dim) = dim_opt else {
            // Stride unknown: the sampled row carried no readable `dim`. The
            // schema declares `dim` NOT NULL, so this is unreachable for
            // well-formed data — but the branch must still fail SAFE. Building
            // without a projection would let a single malformed row bypass the
            // cap entirely, which is precisely the unbounded-residency
            // risk this gate exists to close. Decline instead: the caller
            // falls through to float_scan_from_table and the query is still
            // answered correctly.
            return Ok(false);
        };
        let stride: u64 = dim * 4;

        // Step 3: project footprint.
        //
        // OVERHEAD is a fixed per-record allowance of 2_000 bytes above the
        // packed stride. No measurement of it is recorded in code or the SPEC.
        //
        // Below the HNSW threshold (record_count < hnsw_threshold) each record
        // is charged stride + OVERHEAD: one exact FloatBruteForceIndex row.
        //
        // At or above it (record_count >= hnsw_threshold) each record is charged
        // stride + OVERHEAD + graph_allow, where graph_allow = stride + OVERHEAD
        // + 256. Per record that is 2 * stride + 2 * OVERHEAD + 256. The stride
        // is charged twice: once for the exact FloatBruteForceIndex row, and once
        // for the HNSW graph's own flat copy of the vector (`HNSWIndex` keeps
        // every vector in one flat array; `Node` holds no vector). OVERHEAD is
        // doubled by the same two terms. The 256-byte term is a fixed allowance
        // for the neighbour lists and the per-node bookkeeping, with no
        // measurement recorded for it in code or the SPEC.
        const OVERHEAD: u64 = 2_000;
        let graph_allow: u64 = stride + OVERHEAD + 256;

        let projected: u64 = if record_count < self.hnsw_threshold as usize {
            record_count as u64 * (stride + OVERHEAD)
        } else {
            record_count as u64 * (stride + OVERHEAD + graph_allow)
        };

        // Step 4: charge the ledger. The state lock is held for this whole
        // call, so the charge and the cached index below cannot interleave
        // with another build or a drop in this store.
        if !state.float_indices.reserve(model_id, projected) {
            // Refuse admission. The query falls back to float_scan_from_table,
            // which returns correct results without allocating the index.
            // No throw, no empty result when rows exist.
            state.admission_refusal_count += 1;
            let ledger = state.float_indices.ledger();
            report!({
                use std::time::{SystemTime, UNIX_EPOCH};
                let ts = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs_f64())
                    .unwrap_or(0.0);
                let mut tags = std::collections::HashMap::new();
                tags.insert("kit".to_string(), "SynapseKit".to_string());
                tags.insert("model_id".to_string(), model_id.to_string());
                tags.insert("projected_bytes".to_string(), projected.to_string());
                tags.insert("resident_total_bytes".to_string(), ledger.reserved_bytes().to_string());
                tags.insert(
                    "ceiling_bytes".to_string(),
                    ledger.ceiling_bytes().map_or_else(|| "none".to_string(), |c| c.to_string()),
                );
                StatSample::metric(
                    "synapsekit.float_index.admission_refused".to_string(),
                    1.0,
                    tags,
                    ts,
                )
            });
            return Ok(false);
        }
        // ── End admission gate ────────────────────────────────────────────────

        // Admitted: fetch all records and build. A build that ends without
        // caching an index, by error or by finding no rows, credits its
        // charge back before returning.
        match self.build_float_index_from_table(model_id, serving_gen) {
            Ok(Some((index, record_count))) => {
                #[cfg(test)]
                self.run_hnsw_install_interleave_locked(state, HnswInstallSite::ExactBuild);
                // The lock is held from routing through this insert, so the
                // cached generation cannot change between the fetch and install.
                if state.serving_generations.get(model_id).copied().unwrap_or(serving_gen) != serving_gen {
                    state.float_indices.release_unbuilt(model_id);
                    return Ok(false);
                }
                state.float_indices.insert(model_id, index);
                state.float_index_generations.insert(model_id.to_string(), serving_gen);
                // Record the live count so find_nearest_float can decide whether
                // to activate HNSW on the next query. Only set when building the
                // index from the table; add_payload increments this value for
                // subsequent incremental inserts.
                state.live_float_counts.insert(model_id.to_string(), record_count);
                Ok(true)
            }
            Ok(None) => {
                state.float_indices.release_unbuilt(model_id);
                Ok(false)
            }
            Err(e) => {
                state.float_indices.release_unbuilt(model_id);
                Err(e)
            }
        }
    }
}

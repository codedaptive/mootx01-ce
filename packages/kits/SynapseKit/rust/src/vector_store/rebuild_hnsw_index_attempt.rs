//! `VectorStore`: one guarded HNSW rebuild attempt.

use super::*;

impl VectorStore {
    /// One HNSW rebuild attempt for `model_id`: the whole of
    /// `rebuild_hnsw_index`, reporting whether it applied its table read or
    /// abandoned it. Each attempt takes its own flip epoch and membership
    /// stamp before its table read, so a retry reads the rows the write that
    /// abandoned the previous attempt committed. A cached generation change
    /// also prevents the built graph from installing under a newer selection.
    pub(super) fn rebuild_hnsw_index_attempt(&self, model_id: &str) -> Result<HnswRebuildOutcome, SynapseKitError> {
        // Read the serving generation BEFORE fetching float records so the
        // generation filter in fetch_float_records scopes the build correctly.
        // serving_generation() is registry-aware: on a fresh reopen it queries
        // the vector_generations table rather than relying on the empty state cache.
        let epoch = self.registry_flip_epoch()?;
        // Taken before the table read: any serving row change after it makes
        // the read stale for this model.
        let stamp = self.hnsw_membership_stamp_now(model_id)?;
        let serving_gen = self.serving_generation(model_id)?;
        let records = self.fetch_float_records(model_id, serving_gen)?;
        #[cfg(test)]
        self.run_hnsw_install_interleave(HnswInstallSite::Rebuild)?;
        {
            let mut state = self.state.lock()
                .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
            // A publish flip that overlapped the reads above may have shown
            // them a serving generation that rolls back. Neither the graph
            // built from those rows nor a delete decided by them may outlive
            // the flip, so the rebuild is skipped: the resident graph and the
            // persisted rows stay as they were. A committed publish rebuilds
            // every model it swaps once its flip closes.
            if !Self::registry_read_is_committed(&state, epoch) {
                return Ok(HnswRebuildOutcome::Abandoned);
            }
            // A serving write, delete or invalidation of this model since the
            // stamp is missing from the rows read above or still in them.
            // Neither the graph built from them nor a delete decided by an
            // empty read is applied; the resident graph, which that change
            // already reached, stays, or the next query loads. A swap retries
            // the attempt (SPEC B-13h).
            if Self::hnsw_membership_stamp(&state, model_id) != stamp {
                return Ok(HnswRebuildOutcome::Abandoned);
            }
            if records.is_empty() {
                state.hnsw_indices.remove(model_id);
                state.live_float_counts.remove(model_id);
                // Delete any stale rows for this partition.
                drop(state);
                self.storage.row_store()
                    .delete("hnsw_graph", &StoragePredicate::Eq(
                        Column::new("hnsw_graph", "model_id"),
                        TypedValue::Text(model_id.to_string()),
                    ))
                    .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
                return Ok(HnswRebuildOutcome::Applied);
            }
            let record_count = records.len() as u32;
            let mut hnsw = HNSWIndex::new_default();
            // Content-stable bulk build order (SPEC B-13b): sort rows by
            // (fnv1a64(payload bytes) ASC, key ASC) before insertion so
            // identical content yields an identical graph across independent
            // builds. fetch_float_records sorts by key alone, and keys ride
            // per-run-random item UUIDs — that order is stable within one
            // estate but NOT across provisionings of the same content
            // The key remains the final backstop for
            // byte-identical vectors, which are interchangeable for every
            // ordering consumer.
            let mut build_order: Vec<(u64, &(VectorRecordKey, VectorPayload))> = records
                .iter()
                .map(|r| (crate::engine::fnv1a64(&r.1.bytes), r))
                .collect();
            build_order.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1 .0.cmp(&b.1 .0)));
            let items: Vec<(String, String, Vec<f32>)> = build_order
                .iter()
                .filter_map(|(_, (key, payload))| {
                    payload.as_f32_vec().ok().map(|f| (key.item_id.clone(), model_id.to_string(), f))
                })
                .collect();
            // The payload bytes are no longer needed; free them before the
            // graph allocates its own vector store.
            drop(build_order);
            drop(records);
            // BUILD SPEED:
            //
            // 1. Stored norms. Each node's vector norm is computed ONCE when
            //    the node is created and kept beside the vector; every cosine
            //    distance divides by stored norms instead of re-summing the
            //    node's squares on each call. The norm is the same index-order
            //    f32 sum the per-call form computed, so every distance — and
            //    therefore the graph and every search result — is bit-identical
            //    to the per-call form.
            //
            // 2. Parallel deterministic build. `build_bulk` links rows in
            //    fixed batches of HNSW_BUILD_BATCH: each batch's neighbour
            //    searches run on worker threads against the graph as it stood
            //    at the batch start (plus an exact scan of the batch's earlier
            //    rows), then edges are written sequentially in row order, and
            //    back-edge shrinks run in parallel per target in row order.
            //    No task writes shared state and every write happens in a fixed
            //    order, so the same rows in the same order give the same graph
            //    on every run, at every thread count. Full
            //    argument on HNSWIndex::build_bulk.
            hnsw.build_bulk(items, crate::engine::hnsw_index::default_build_threads());
            // The graph and its rows share the one fetch generation. A cache
            // refresh that selected another generation forbids this install.
            hnsw.set_generation(serving_gen);
            if state.serving_generations.get(model_id).copied().unwrap_or(serving_gen) != serving_gen {
                return Ok(HnswRebuildOutcome::Abandoned);
            }
            state.hnsw_indices.insert(model_id.to_string(), hnsw);
            state.live_float_counts.insert(model_id.to_string(), record_count);
            *state.hnsw_build_count.entry(model_id.to_string()).or_insert(0) += 1;
        } // Release mutex before I/O.
        self.persist_hnsw_graph(model_id)?;
        Ok(HnswRebuildOutcome::Applied)
    }
}

//! `VectorStore`: loading a persisted HNSW graph on the query path.

use super::*;

impl VectorStore {
    /// Load the HNSW graph for one modelID from the `hnsw_graph` table.
    ///
    /// Queries `hnsw_graph` for rows matching `model_id`, builds the
    /// `node_idx → (item_id, bytes)` map from the float records in `vectors`,
    /// reconstructs the `HNSWIndex` via `load_from_graph_rows`, and stores the
    /// result in `hnsw_indices`. Nodes whose float vector is missing from the
    /// `vectors` table (deleted since last persist) are silently excluded —
    /// they cannot surface as search results. Serving-generation float rows
    /// missing from the topology are inserted one at a time in B-13b's
    /// `(fnv1a64(bytes), key)` order (SPEC B-13h). Installing a graph that gained
    /// members marks it dirty so `flush()` persists the grown topology.
    ///
    /// If no rows exist in the table (graph never built for this partition), this
    /// is a no-op: `hnsw_indices` is not modified, and `find_nearest_float` falls
    /// back to exact scan until a swap builds a first graph. Does NOT increment
    /// `hnsw_build_count` — a load is not a rebuild.
    ///
    /// Install guard (SPEC B-13h): the load installs only into a vacant slot,
    /// so it never replaces a graph a rebuild or another load installed while
    /// it was reading. A serving write, delete or invalidation of `model_id`
    /// between its table reads and the install abandons the loaded graph; the
    /// caller uses a generation-matching exact index or the table scan and the
    /// next query loads again. A cached selection different from the fetch
    /// generation also prevents installation.
    ///
    /// Must NOT be called with the state mutex held (I/O outside the lock).
    pub(super) fn load_hnsw_graph_if_present(&self, model_id: &str) -> Result<(), SynapseKitError> {
        // The serving generation below is read without the state lock; the
        // epoch taken first tells whether a publish flip overlapped the load.
        let epoch = self.registry_flip_epoch()?;
        // Taken before the table reads: any serving row change after it makes
        // the loaded graph stale for this model.
        let stamp = self.hnsw_membership_stamp_now(model_id)?;
        // 1. Query hnsw_graph rows for this partition.
        let graph_rows = self.query_hnsw_graph_rows(model_id)?;
        if graph_rows.is_empty() {
            return Ok(());
        }

        // 2. Determine serving generation (registry-aware: works on fresh reopen
        //    where the state cache is empty). This is the expected_generation for
        //    both float-record scoping and graph-row filtering.
        let serving_gen = self.serving_generation(model_id)?;

        // 3. Fetch float records for the serving generation only, to build the
        //    node_idx → (item_id, bytes) map.
        let float_records = self.fetch_float_records(model_id, serving_gen)?;
        // Build item_id → bytes lookup from the float lane.
        let mut item_bytes: std::collections::HashMap<String, Vec<u8>> =
            std::collections::HashMap::with_capacity(float_records.len());
        for (key, payload) in &float_records {
            item_bytes.insert(key.item_id.clone(), payload.bytes.clone());
        }

        // Build node_idx → (item_id, bytes) map. Each node_idx maps to the
        // node_id (item_id) in the graph row, looked up against float records.
        // Nodes absent from item_bytes (deleted vectors) get no entry here;
        // load_from_graph_rows gives each one a tombstone placeholder.
        let mut node_bytes: std::collections::HashMap<i32, (String, Vec<u8>)> =
            std::collections::HashMap::new();
        // Track node_idx already seen (graph rows may have multiple layers per node).
        let mut seen: std::collections::HashSet<i32> = std::collections::HashSet::new();
        let mut graph_item_ids: std::collections::HashSet<&str> = std::collections::HashSet::new();
        for row in &graph_rows {
            graph_item_ids.insert(row.node_id.as_str());
            if !seen.insert(row.node_idx) {
                continue;
            }
            if let Some(bytes) = item_bytes.get(&row.node_id) {
                node_bytes.insert(row.node_idx, (row.node_id.clone(), bytes.clone()));
            }
            // Absent from item_bytes → deleted vector. Not added to node_bytes;
            // load_from_graph_rows allocates a tombstone placeholder.
        }
        let mut insert_order: Vec<(u64, &(VectorRecordKey, VectorPayload))> = float_records
            .iter()
            .filter(|(key, _)| !graph_item_ids.contains(key.item_id.as_str()))
            .map(|record| (crate::engine::fnv1a64(&record.1.bytes), record))
            .collect();

        // 4. Reconstruct the HNSWIndex from the persisted rows.
        // serving_gen was determined above via serving_generation() (registry-
        // aware), so this is correct even on a fresh process reopen where the
        // state cache is empty.
        let mut hnsw = HNSWIndex::new_default();
        hnsw.load_from_graph_rows(&graph_rows, &node_bytes, model_id, serving_gen);

        if !hnsw.has_graph() {
            // All nodes were deleted: nothing to load.
            return Ok(());
        }

        // Reconcile membership only after a persisted topology loaded successfully.
        // The B-13b order makes identical loads deterministic within this port;
        // incremental insert preserves the loaded topology without a bulk build.
        insert_order.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1 .0.cmp(&b.1 .0)));
        let original_live_count = hnsw.live_count();
        for (_, (key, payload)) in insert_order {
            if let Ok(vector) = payload.as_f32_vec() {
                hnsw.insert(key.item_id.clone(), model_id.to_string(), vector);
            }
        }
        let inserted_count = hnsw.live_count() - original_live_count;
        #[cfg(test)]
        self.run_hnsw_install_interleave(HnswInstallSite::Load)?;

        // 5. Store the loaded graph only if a concurrent load has not installed one.
        // A load that overlapped a publish flip may have matched the rows of a
        // generation that rolls back; it is not stored, and the caller answers
        // from the exact index. Only an installed, grown graph may become dirty:
        // a dirty partition with no resident graph makes flush delete its rows.
        let mut state = self.state.lock()
            .map_err(|e| SynapseKitError::StoreUnavailable(e.to_string()))?;
        if !Self::registry_read_is_committed(&state, epoch) {
            return Ok(());
        }
        // A serving write, delete or invalidation of this model since the
        // stamp is missing from this graph or still in it: abandon it, the
        // next query loads again (SPEC B-13h).
        if Self::hnsw_membership_stamp(&state, model_id) != stamp {
            return Ok(());
        }
        // The cached selection and captured graph are checked under this lock.
        if state.serving_generations.get(model_id).copied().unwrap_or(serving_gen) != serving_gen {
            return Ok(());
        }
        // A graph installed while this load was reading is never replaced.
        match state.hnsw_indices.entry(model_id.to_string()) {
            std::collections::hash_map::Entry::Vacant(entry) => {
                entry.insert(hnsw);
                if inserted_count > 0 {
                    state.hnsw_graph_dirty.insert(model_id.to_string());
                }
            }
            std::collections::hash_map::Entry::Occupied(_) => {}
        }
        Ok(())
    }
}

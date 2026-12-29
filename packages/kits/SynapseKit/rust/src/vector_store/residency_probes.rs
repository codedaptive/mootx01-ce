//! `VectorStore`: residency and counter probes.

use super::*;

impl VectorStore {
    /// Count persisted rows in the `hnsw_graph` table for one modelID (test helper).
    ///
    /// Not part of the stable production API — exposed for integration tests in `tests/`.
    pub fn hnsw_graph_row_count(&self, model_id: &str) -> Result<usize, SynapseKitError> {
        let _permit = self.admission.ordinary()?;
        let rows = self.query_hnsw_graph_rows(model_id)?;
        Ok(rows.len())
    }

    /// Return the number of times the HNSW graph was rebuilt (not loaded) for
    /// one modelID (test helper).
    ///
    /// Loads from the table do not increment it, so a restart that loads the graph leaves this at 0.
    /// Not part of the stable production API — exposed for integration tests in `tests/`.
    pub fn hnsw_build_count_for(&self, model_id: &str) -> u32 {
        self.state.lock()
            .map(|s| *s.hnsw_build_count.get(model_id).unwrap_or(&0))
            .unwrap_or(0)
    }

    /// True when an HNSW graph is resident in memory for `model_id`.
    ///
    /// The positive residency probe for the HNSW persistence tests: build-count
    /// instruments prove no REBUILD happened, but both the loaded-graph path
    /// and the exact-scan fallback leave it at zero — only this probe
    /// distinguishes "served from the loaded graph" from "fallback quietly
    /// covered it".
    pub fn hnsw_index_resident(&self, model_id: &str) -> bool {
        self.state.lock()
            .map(|s| s.hnsw_indices.contains_key(model_id))
            .unwrap_or(false)
    }

    /// True when a `FloatBruteForceIndex` is resident in memory for `model_id`.
    ///
    /// Used by admission tests to assert whether the float index was cached
    /// or refused. When the admission gate refuses a build the index is not
    /// cached and this probe returns false, confirming the refusal. Absent the
    /// gate, the index would always be resident after the first query on a
    /// non-empty estate.
    pub fn float_index_resident(&self, model_id: &str) -> bool {
        self.state.lock()
            .map(|s| s.float_indices.contains_key(model_id))
            .unwrap_or(false)
    }

    /// Total count of float-index admission refusals since this `VectorStore`
    /// was opened. Incremented once per `ensure_float_index_built_locked` call
    /// whose charge the ledger refused. A refused build falls
    /// back to the table-scan path and returns correct results; refusals are
    /// counted so tests can assert the gate fired.
    pub fn admission_refusal_count(&self) -> u64 {
        self.state.lock()
            .map(|s| s.admission_refusal_count)
            .unwrap_or(0)
    }

    /// Live slots of the resident float index of `model_id` at the logical
    /// position `(item_id, vector_index)`, or `None` when no float index is
    /// resident. Test probe: the mirror keeps it at most 1.
    #[cfg(test)]
    pub(crate) fn float_index_live_slot_count(&self, item_id: &str, vector_index: u32, model_id: &str) -> Option<usize> {
        let state = self.state.lock().ok()?;
        state.float_indices.get(model_id).map(|idx| idx.live_slot_count(item_id, vector_index, model_id))
    }

    /// Node counts `(total, live)` of the HNSW graph resident for
    /// `model_id`, or `None` when none is resident. Test probe: two graphs
    /// over the same live rows answer the same queries, so a test tells them
    /// apart by size.
    #[cfg(test)]
    pub(crate) fn hnsw_resident_node_counts(&self, model_id: &str) -> Option<(usize, usize)> {
        let state = self.state.lock().ok()?;
        state.hnsw_indices.get(model_id).map(|g| (g.total_count(), g.live_count()))
    }
}

//! `VectorStore`: the float table scan and its page size.

use super::*;

impl VectorStore {
    /// Table-scan float NN search over the model's serving-generation float
    /// rows: returns the `k` best-scoring by distance. `nearest = true` keeps
    /// the SMALLEST distances, `false` the largest.
    ///
    /// The rows are read in pages of `item_id`-ordered keyset queries
    /// (`float_scan_page_rows` rows each, from a byte budget) and every row is
    /// scored straight from its payload bytes (`distance_from_bytes`): no
    /// vector is decoded per candidate and no key is built per candidate. A
    /// bounded `FloatScanTopK` keeps the `k` best, copying a candidate only
    /// when it earns a place. Peak heap is one page plus the `k` retained
    /// ids, not the table. What remains per row is the storage layer's own row
    /// bookkeeping: `query_projected` hands back each page as owned
    /// `StorageRow`s (PersistenceKit).
    ///
    /// Equal distances are ordered by (vec_hash ASC, item_id ASC,
    /// vector_index ASC), the engine order the resident float index applies
    /// (SPEC B-13), so the scan and the index return the same list.
    ///
    /// A scan is several queries, so a publish flip can land between two
    /// pages. The serving generation is read before the scan and again after
    /// it; when it moved the scan runs again under the new generation
    /// (`FLOAT_SCAN_GENERATION_ATTEMPTS` tries), and a generation that never
    /// settles is `StoreUnavailable` rather than a ranking over two
    /// generations.
    ///
    /// All three metrics are computed inline, each lower-is-better:
    ///
    /// - "cosine": 1 − cos(a,b). Scale-invariant; the default.
    /// - "l2": Euclidean distance √Σ(aᵢ−bᵢ)². Magnitude-sensitive.
    /// - "dot": −Σ(aᵢbᵢ). Lower value = higher dot product = "closer".
    ///
    /// `accepting_item_id`, when given, drops every row of a rejected item
    /// before it is scored.
    pub(super) fn float_scan_from_table(
        &self,
        probe: &[f32],
        model_id: &str,
        k: usize,
        nearest: bool,
        metric: FloatMetric,
        accepting_item_id: Option<&dyn Fn(&str) -> bool>,
    ) -> Result<(i64, Vec<(f32, String)>), SynapseKitError> {
        // serving_generation() is registry-aware, so the scan is scoped to the
        // serving generation even on a fresh process reopen where the state
        // cache is empty.
        let settled = scan_under_stable_serving_generation(
            FLOAT_SCAN_GENERATION_ATTEMPTS,
            || self.serving_generation(model_id),
            |generation| {
                self.scan_float_pages(
                    probe, model_id, generation, k, nearest, metric, accepting_item_id,
                )
            },
        )?;
        settled.ok_or_else(|| {
            SynapseKitError::StoreUnavailable(format!(
                "the serving generation of model {model_id} kept changing during a float table scan"
            ))
        })
    }

    /// Rows per page for a float scan of `dim`-float vectors.
    pub(super) fn float_scan_page_rows_for(&self, dim: usize) -> usize {
        #[cfg(any(test, feature = "test-support"))]
        {
            let forced = self
                .float_scan_page_rows_override
                .load(std::sync::atomic::Ordering::Relaxed);
            if forced != 0 {
                return forced;
            }
        }
        float_scan_page_rows(dim, FLOAT_SCAN_PAGE_BUDGET_BYTES)
    }

    /// Test-only (tests and the `test-support` feature): force the float
    /// table scan to `rows` rows per page so a small table crosses page
    /// boundaries. Zero restores the byte-budget default.
    #[cfg(any(test, feature = "test-support"))]
    pub fn set_float_scan_page_rows_for_testing(&self, rows: usize) {
        self.float_scan_page_rows_override
            .store(rows, std::sync::atomic::Ordering::Relaxed);
    }
}

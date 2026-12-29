//! `HNSWIndex::search`: the approximate k-nearest search.

use super::*;

impl HNSWIndex {
    // MARK: - Search

    /// Find the k approximate nearest neighbours (cosine metric).
    ///
    /// Traverses the layered graph from the top layer to layer 0, collecting
    /// `efSearch` candidates at layer 0 via greedy best-first. Filters to
    /// `model_id` and returns the top k.
    ///
    /// Distance convention: `((cosine_distance × 10_000).round()) as i32` —
    /// matches VectorMatch.distance in the float lane (same as the
    /// FloatBruteForceIndex path in VectorStore.find_nearest_float).
    ///
    /// Returns `SynapseKitError::InvalidPayload` if the probe dimension mismatches
    /// the index's established stride.
    pub fn search(
        &self,
        probe: &[f32],
        model_id: &str,
        k: usize,
    ) -> Result<Vec<VectorMatch>, SynapseKitError> {
        let live_count = self.nodes.iter().filter(|n| !n.tombstoned).count();
        if live_count == 0 || k == 0 {
            return Ok(Vec::new());
        }
        let ep = match self.entry_point {
            None => return Ok(Vec::new()),
            Some(ep) => ep,
        };

        if let Some(vs) = self.vector_stride {
            if probe.len() * 4 != vs {
                return Err(SynapseKitError::InvalidPayload(format!(
                    "HNSWIndex.search: probe has {} floats; expected {}",
                    probe.len(),
                    vs / 4
                )));
            }
        }

        let mut cur_ep = ep;
        let probe_norm = vector_norm(probe);

        // Upper layers: single-candidate greedy descent to the layer-0 entry point.
        if self.max_layer > 0 {
            for lc in (1..=self.max_layer).rev() {
                let cands = self.search_layer(probe, probe_norm, &[cur_ep], 1, lc);
                if let Some(&(_, nearest)) = cands.first() {
                    cur_ep = nearest;
                }
            }
        }

        // Layer 0: collect efSearch candidates.
        let cands = self.search_layer(probe, probe_norm, &[cur_ep], HNSW_EF_SEARCH, 0);

        let results: Vec<VectorMatch> = cands
            .into_iter()
            .filter(|&(_, idx)| {
                let i = idx as usize;
                i < self.nodes.len() && self.nodes[i].model_id == model_id
            })
            .take(k)
            .map(|(dist, idx)| {
                let node = &self.nodes[idx as usize];
                VectorMatch {
                    item_id: node.item_id.clone(),
                    distance: (dist * 10_000.0).round() as i32,
                    model_id: node.model_id.clone(),
                    // Rows served by this HNSW instance belong to its generation.
                    // The caller filters graph instances by generation before use,
                    // so self.generation equals the
                    // serving generation at the time this search fires.
                    generation: self.generation,
                score: None,
                }
            })
            .collect();

        Ok(results)
    }
}

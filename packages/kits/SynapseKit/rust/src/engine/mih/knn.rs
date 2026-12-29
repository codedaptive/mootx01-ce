//! `MIHIndex::knn`: progressive-radius exact k-NN with the enumeration-budget guard.

use super::*;

impl MIHIndex {
    // ── Progressive-radius k-NN (§1.4) with enumeration-budget guard ────────

    /// The EXACT k-NN algorithm with progressive radius expansion.
    ///
    /// Correctness invariant (§1.4): after processing total radius r, every
    /// code at full Hamming distance ≤ r has been examined. Stopping rule
    /// (heap full AND worst_dist ≤ r) guarantees no un-examined code can
    /// displace a retained neighbour. Output == BruteForce output.
    ///
    /// Enumeration-budget guard: before each new radius, the projected
    /// cumulative flip-mask count is compared to `budget` (max(n, 2^20)
    /// unless overridden). When the projection exceeds the budget and the
    /// heap is not yet exact, the function falls back to `brute_scan`
    /// — an O(n) scan that is identical in result to the enumeration.
    /// Budget arithmetic is integer-only, so the fallback radius is reproducible.
    pub(super) fn knn(
        &self,
        probe: &Engram,
        k: usize,
        filter: Option<&MetadataFilter>,
    ) -> Vec<DenseHit> {
        let n = self.live_count;
        // Budget: max(n, 2^20) unless caller supplied a fixed override.
        let budget: usize = self.mask_budget.unwrap_or_else(|| n.max(1 << 20));

        // seen: one flag per slot, set when the record has been
        // full-distance-checked, so no record is processed more than once
        // across bands and radii. Slots are per full VectorRecordKey, so two
        // records sharing an item_id but differing in vector_index or
        // model_id are checked independently. `seen_count` is the
        // short-circuit's count of distinct records seen.
        let mut seen: Vec<bool> = vec![false; self.slot_keys.len()];
        let mut seen_count: usize = 0;
        let mut heap = BoundedMaxHeap::new(k, n);

        // Precompute probe band keys (constant for the whole loop).
        let probe_bands: Vec<u64> = (0..self.m)
            .map(|t| extract_band(probe, t, self.sub_bits))
            .collect();

        // Running count of flip-mask evaluations across all radii and bands.
        let mut mask_count: usize = 0;

        let mut r: u32 = 0;
        loop {
            let rho   = r / self.m;   // ⌊r/m⌋
            let extra = r % self.m;   // first `extra` bands use rho+1

            // Conservative upper-bound band rho for the projection.
            // (first `extra` bands use rho+1; the rest use rho.)
            let max_band_rho = rho + if extra > 0 { 1 } else { 0 };

            // Projection: m × Σ_{d=0..max_band_rho} C(sub_bits, d).
            // Saturating arithmetic via cumulative_choose — if this saturates
            // to usize::MAX the budget comparison still fires correctly.
            let projected = (self.m as usize)
                .saturating_mul(cumulative_choose(self.sub_bits, max_band_rho));

            // If the projected total would exceed the budget AND the heap is
            // not yet exact, abandon enumeration and fall back to brute scan.
            if mask_count.saturating_add(projected) > budget {
                let is_exact = heap.size() == k && heap.worst_dist() <= r;
                if !is_exact {
                    // Telemetry: emit the enumeration-fallback metric so operators can see
                    // when m was poorly chosen for this estate/query pattern. The metric
                    // (`synapsekit.mih.enumeration_fallback`) is the cross-platform signal.
                    // The `report!` block is a no-op unless monitoring is enabled (one
                    // AtomicBool load off-path), so the timestamp read inside it never
                    // runs on the hot path.
                    report!({
                        use std::time::{SystemTime, UNIX_EPOCH};
                        let ts = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map(|d| d.as_secs_f64())
                            .unwrap_or(0.0);
                        let mut tags = std::collections::HashMap::new();
                        tags.insert("kit".to_string(), "SynapseKit".to_string());
                        tags.insert("m".to_string(), self.m.to_string());
                        tags.insert("n".to_string(), n.to_string());
                        tags.insert("rho".to_string(), max_band_rho.to_string());
                        tags.insert("budget".to_string(), budget.to_string());
                        StatSample::metric(
                            "synapsekit.mih.enumeration_fallback".to_string(),
                            1.0,
                            tags,
                            ts,
                        )
                    });
                    return self.brute_scan(probe, k, filter);
                }
            }

            // Fixed band order 0,1,...,m-1 (§1.8 rule 1).
            for t in 0..self.m as usize {
                let band_rho = rho + if (t as u32) < extra { 1 } else { 0 };
                let query_sub = probe_bands[t];

                self.enumerate_band_candidates_counted(
                    &self.tables[t],
                    query_sub,
                    band_rho,
                    probe,
                    filter,
                    &mut seen,
                    &mut seen_count,
                    &mut heap,
                    &mut mask_count,
                );
            }

            // STOPPING RULE (§1.4): exact.
            if heap.size() == k && heap.worst_dist() <= r { break; }
            // Short-circuit: once every indexed code has been seen, no further
            // candidates exist regardless of how much Hamming space remains.
            // Prevents O(2^subBits) enumeration when n < k.
            if seen_count >= self.live_count { break; }
            if r == 256 { break; }  // fewer than k codes; exhausted
            r += 1;
        }

        // Build DenseHit from sorted heap output ((dist ASC, vec_hash ASC,
        // key ASC)). The key is stored directly in the heap element — no
        // secondary lookup.
        let sorted = heap.sorted_ascending();
        sorted.into_iter().map(|(dist, _, key)| {
            DenseHit {
                key,
                raw_distance: dist as i32,
                metric: DenseMetric::HAMMING,
            }
        }).collect()
    }
}

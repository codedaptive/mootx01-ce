//! `MIHIndex::brute_scan`: the O(n) fallback over the codes.

use super::*;

impl MIHIndex {
    // ── Brute-scan fallback (O(n) over codes) ────────────────────────────────

    /// Full O(n) scan over the live slots.
    ///
    /// Called when the enumeration-budget guard fires. Iterates every stored
    /// code, applies the optional filter, distances via EngramLib (I-7), offers
    /// to a fresh BoundedMaxHeap. Output is identical to BruteForceIndex::search
    /// because it uses the same codes, the same distances, and the same heap.
    pub(super) fn brute_scan(
        &self,
        probe: &Engram,
        k: usize,
        filter: Option<&MetadataFilter>,
    ) -> Vec<DenseHit> {
        let mut heap = BoundedMaxHeap::new(k, self.live_count);
        for (record_key, slot) in &self.slot_of {
            if let Some(f) = filter {
                if !f.accepts(record_key) { continue; }
            }
            let dist = EngramLib::distance(probe, &self.slot_codes[*slot as usize]);
            heap.offer(dist, self.slot_hashes[*slot as usize], record_key.clone());
        }
        // Sort (dist ASC, vec_hash ASC, key ASC) — oracle order (SPEC B-6,
        // full VectorRecordKey for same-item_id disambiguation).
        heap.sorted_ascending().into_iter().map(|(dist, _, key)| {
            DenseHit {
                key,
                raw_distance: dist as i32,
                metric: DenseMetric::HAMMING,
            }
        }).collect()
    }
}

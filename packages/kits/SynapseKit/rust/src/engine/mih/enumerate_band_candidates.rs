//! `MIHIndex::enumerate_band_candidates_counted`: band candidate enumeration.

use super::*;

impl MIHIndex {
    // ── Band candidate enumeration (§1.3) ────────────────────────────────────

    /// Enumerate candidates; increments `mask_count` once per flip-mask evaluated.
    pub(super) fn enumerate_band_candidates_counted(
        &self,
        table: &SubstringTable,
        query_sub: u64,
        rho: u32,
        probe: &Engram,
        filter: Option<&MetadataFilter>,
        seen: &mut Vec<bool>,
        seen_count: &mut usize,
        heap: &mut BoundedMaxHeap,
        mask_count: &mut usize,
    ) {
        colex_flip_masks(self.sub_bits, rho, |flip_mask| {
            *mask_count += 1;
            let lookup_key = query_sub ^ flip_mask;
            if let Some(posting) = table.map.get(&lookup_key) {
                // posting is sorted ascending by slot (§1.2 invariant), a
                // deterministic order; postings hold live slots only.
                for &slot in posting {
                    let s = slot as usize;
                    // Deduplicate by slot, one per full VectorRecordKey, so two
                    // records sharing the same item_id (differing in
                    // vector_index or model_id) are each checked independently
                    // — neither is suppressed as "already seen." Filtered items are still
                    // marked seen so they are not re-examined from other bands.
                    if seen[s] { continue; }
                    seen[s] = true;
                    *seen_count += 1;
                    let record_key = &self.slot_keys[s];

                    // Per-record metadata filter applied after deduplication.
                    if let Some(f) = filter {
                        if !f.accepts(record_key) { continue; }
                    }

                    // I-7: ALL distances through EngramLib (SubstrateKernel).
                    let dist = EngramLib::distance(probe, &self.slot_codes[s]);
                    // vec_hash is the FNV-1a of the engram's wire bytes — the
                    // same 32 bytes the brute-force engine hashes from the
                    // payload, so both engines produce identical tie orders
                    // (conformance gate).
                    heap.offer(dist, self.slot_hashes[s], record_key.clone());
                }
            }
        });
    }
}

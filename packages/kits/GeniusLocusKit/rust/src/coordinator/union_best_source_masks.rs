//! `EstateCoordinator::union_best_source_masks`: The five supply-lane bits per row, in the order of
//! `ids` (locus, locusGraph, bm25, Hamming, dense).

use super::*;

impl EstateCoordinator {
    /// The five supply-lane bits per row, in the order of `ids` (locus, locusGraph, bm25, Hamming,
    /// dense).
    pub(super) fn union_best_source_masks(
        ids: &[String],
        locus: &HashMap<String, (usize, f32)>,
        graph: &HashMap<String, (usize, f32)>,
        bm25: &HashMap<String, (usize, f32)>,
        vector: &HashMap<String, (usize, f32)>,
        dense: &HashMap<String, (usize, f32)>,
    ) -> Vec<u16> {
        ids.iter().map(|id| {
            let mut mask: u16 = 0;
            if locus.contains_key(id) { mask |= 1 << 0; }
            if graph.contains_key(id) { mask |= 1 << 1; }
            if bm25.contains_key(id) { mask |= 1 << 2; }
            if vector.contains_key(id) { mask |= 1 << 3; }
            if dense.contains_key(id) { mask |= 1 << 4; }
            mask
        }).collect()
    }
}

//! `EstateCoordinator::record_supply_lane_ranks`: Record the five candidate-supply lanes' 1-based
//! ranks on the rows from the per-id `(rank, score)` maps (0-based positions in each lane's capped
//! list).

use super::*;

impl EstateCoordinator {
    /// Record the five candidate-supply lanes' 1-based ranks on the rows
    /// from the per-id `(rank, score)` maps (0-based positions in each
    /// lane's capped list).
    pub(super) fn record_supply_lane_ranks(
        rows: &mut crate::recall_ranker::RecallRows,
        locus: &HashMap<String, (usize, f32)>,
        graph: &HashMap<String, (usize, f32)>,
        bm25: &HashMap<String, (usize, f32)>,
        vector: &HashMap<String, (usize, f32)>,
        dense: &HashMap<String, (usize, f32)>,
    ) {
        let positions = |m: &HashMap<String, (usize, f32)>| -> HashMap<String, usize> {
            m.iter().map(|(id, (rank, _))| (id.clone(), *rank)).collect()
        };
        rows.record_lane("locus", &positions(locus), false);
        rows.record_lane("graph", &positions(graph), false);
        rows.record_lane("bm25", &positions(bm25), false);
        rows.record_lane("hamming", &positions(vector), false);
        rows.record_lane("dense", &positions(dense), false);
    }
}

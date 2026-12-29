// fuse_scored.rs: `fuse_scored`, fusion over per-lane score-sorted lists.

use std::collections::HashMap;

use super::fuse;
use crate::engine::sparse_types::{FusedHit, LaneTag};

// MARK: - fuse_scored (convenience — scored lists)

/// Fuse per-lane score lists (highest score = rank 1) into `Vec<FusedHit>`.
///
/// A convenience wrapper for callers that have per-lane scores and a
/// pre-sorted order rather than pre-computed ranks. The position within
/// each lane's slice (0-based index) becomes the 1-based rank. Callers
/// are responsible for sorting their slices before passing (score
/// descending, item_id ascending on ties). Duplicate item_ids within
/// the same lane are deduplicated via the primary `fuse` function.
///
/// # Parameters
/// - `scored_lists`: For each lane, a score-sorted slice of
///   `(item_id, score)` pairs where higher score is better and index 0
///   corresponds to rank 1.
/// - `weights`: Weight per lane.
/// - `rrf_k`: RRF smoothing constant. Must be > 0.
///
/// # Returns
/// `Vec<FusedHit>` sorted by `fused_score` DESC, then `item_id` ASC.
pub fn fuse_scored(
    scored_lists: &HashMap<LaneTag, Vec<(String, f32)>>,
    weights: &HashMap<LaneTag, f32>,
    rrf_k: f32,
) -> Vec<FusedHit> {
    let mut ranked_lists: HashMap<LaneTag, Vec<(String, usize)>> = HashMap::new();
    let mut lane_scores: HashMap<LaneTag, HashMap<String, f32>> = HashMap::new();

    for (lane, scored_list) in scored_lists {
        let mut ranked: Vec<(String, usize)> = Vec::with_capacity(scored_list.len());
        let mut raw_scores: HashMap<String, f32> = HashMap::with_capacity(scored_list.len());

        for (idx, (item_id, score)) in scored_list.iter().enumerate() {
            // Position 0 in the slice = rank 1.
            ranked.push((item_id.clone(), idx + 1));
            raw_scores.insert(item_id.clone(), *score);
        }

        ranked_lists.insert(*lane, ranked);
        lane_scores.insert(*lane, raw_scores);
    }

    fuse(&ranked_lists, Some(&lane_scores), weights, rrf_k)
}

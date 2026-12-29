// fuse.rs: `fuse`, Reciprocal Rank Fusion over per-lane ranked lists.

use std::collections::HashMap;

use crate::engine::sparse_types::{FusedHit, LaneTag};

// MARK: - fuse (primary — ranked lists)

/// Fuse per-lane ranked lists into a sorted `Vec<FusedHit>`.
///
/// # Parameters
/// - `ranked_lists`: For each lane, an ordered slice of
///   `(item_id, rank)` pairs. `rank` is 1-based (rank 1 = best
///   position). Duplicate item IDs within the same lane are
///   automatically deduplicated: only the first (best-rank) occurrence
///   is kept. This prevents double-counting RRF contributions from the
///   same item appearing twice in a lane.
/// - `lane_scores`: Optional per-lane raw-score map used to populate
///   `FusedHit.per_lane`. If `None`, no per-lane breakdown is stored.
///   Entries present in `ranked_lists` but absent from `lane_scores`
///   for that lane produce no `per_lane` entry; the fused score is
///   still computed from rank.
/// - `weights`: Weight per lane. Lanes absent from `weights` default
///   to zero contribution. Weights do not need to sum to 1.
/// - `rrf_k`: The RRF smoothing constant. Must be > 0 (Cormack et al.
///   recommend 60). Panics if `rrf_k <= 0`.
///
/// # Returns
/// `Vec<FusedHit>` sorted by `fused_score` DESC, then `item_id` ASC.
pub fn fuse(
    ranked_lists: &HashMap<LaneTag, Vec<(String, usize)>>,
    lane_scores: Option<&HashMap<LaneTag, HashMap<String, f32>>>,
    weights: &HashMap<LaneTag, f32>,
    rrf_k: f32,
) -> Vec<FusedHit> {
    // rrf_k must be positive: rrf_k + rank is the denominator of the RRF
    // term. rrf_k <= 0 with rank = 0 produces division-by-zero or NaN;
    // rrf_k < 0 with small rank inverts the ranking. Valid domain: rrf_k > 0.
    assert!(rrf_k > 0.0, "rrf_k must be > 0 (received {}); valid domain is rrf_k > 0", rrf_k);

    // Accumulate fused scores and per-lane raw scores keyed by item_id.
    let mut fused_scores: HashMap<String, f32> = HashMap::new();
    let mut per_lane_by_item: HashMap<String, HashMap<LaneTag, f32>> = HashMap::new();

    for (lane, ranked_list) in ranked_lists {
        let weight = weights.get(lane).copied().unwrap_or(0.0);
        let raw_scores = lane_scores.and_then(|ls| ls.get(lane));

        // Deduplicate per lane: keep only the first (best-rank) occurrence
        // of each item_id. A duplicate would double-count the RRF contribution
        // for that item within this lane, violating the RRF formula which
        // sums exactly one term per (lane, item) pair (arch spec §5.2).
        let mut seen_in_lane: std::collections::HashSet<&str> = std::collections::HashSet::new();

        for (item_id, rank) in ranked_list {
            // Skip duplicate item_ids: only the first (best-rank) occurrence
            // contributes one RRF term per lane per item.
            if !seen_in_lane.insert(item_id.as_str()) {
                continue;
            }

            // RRF term: weight · 1/(rrf_k + rank), rank is 1-based.
            // rrf_k prevents overweighting of rank-1 results (the
            // smoothing constant from Cormack et al. 2009).
            let rrf_term = weight / (rrf_k + *rank as f32);
            *fused_scores.entry(item_id.clone()).or_insert(0.0) += rrf_term;

            // Copy raw lane score into the per-lane breakdown if the
            // caller supplied one. Absence is fine — fused score is
            // always computed from rank.
            if let Some(raw_score) = raw_scores.and_then(|rs| rs.get(item_id.as_str())) {
                per_lane_by_item
                    .entry(item_id.clone())
                    .or_default()
                    .insert(*lane, *raw_score);
            }
        }
    }

    // Build the result vector from accumulated scores.
    let mut hits: Vec<FusedHit> = fused_scores
        .into_iter()
        .map(|(item_id, score)| {
            let per_lane = per_lane_by_item.remove(&item_id).unwrap_or_default();
            FusedHit::with_lanes(item_id, score, per_lane)
        })
        .collect();

    // Sort: fused_score DESC, item_id ASC on exact ties. Among items with equal
    // fused scores, the smaller item_id sorts first, so the order is deterministic.
    // This matches the HybridRecall tie-break (SPEC B-4, docs/reference/CORPUSKIT_SPEC.md:892-899:
    // ties broken by id.uuidString ascending).
    hits.sort_by(|a, b| {
        b.fused_score
            .partial_cmp(&a.fused_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.item_id.cmp(&b.item_id))
    });

    hits
}

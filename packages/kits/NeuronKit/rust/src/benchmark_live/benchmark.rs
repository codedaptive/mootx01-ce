// benchmark_live/benchmark.rs
//
// The `benchmark` function.

use genius_locus_kit::branches::EstateBranch;
use locus_kit::filter::RecallFrame;
use crate::benchmark_scoring::score;

use super::BenchmarkReport;

/// Score a branch's recall fidelity against an origin corpus (spec B-7).
///
/// For each query frame, recall from `branch` and collect the returned
/// drawer ids; then delegate every metric to `benchmark_scoring::score`
/// over (`expected_ids`, the per-query found-id lists). For MRR alignment,
/// query frame `i` is paired with `expected_ids[i]` by the scorer, so a
/// caller should keep query frames index-aligned with `expected_ids` (one
/// frame per corpus entry).
///
/// READ-ONLY: issues only `branch.recall_with(_, now)`; no estate write verbs.
pub fn benchmark(
    branch: &EstateBranch,
    expected_ids: &[String],
    query_frames: Vec<RecallFrame>,
    now: i64,
) -> BenchmarkReport {
    let mut found_per_query: Vec<Vec<String>> = Vec::with_capacity(query_frames.len());
    for frame in query_frames {
        let drawers = branch.recall_with(frame, now);
        found_per_query.push(drawers.into_iter().map(|d| d.id).collect());
    }

    let s = score(expected_ids, &found_per_query);

    BenchmarkReport {
        branch_id: branch.branch_id.to_string(),
        query_count: s.query_count,
        recall_overlap: s.recall_overlap,
        recall_precision: s.recall_precision,
        mean_reciprocal_rank: s.mean_reciprocal_rank,
        not_found_in_branch: s.not_found_in_branch,
        new_in_branch: s.new_in_branch,
        evaluated_at: now,
    }
}

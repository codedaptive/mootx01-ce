// tournament_live/run_tournament.rs
//
// The `run_tournament` function.

use genius_locus_kit::branches::EstateBranch;
use locus_kit::filter::RecallFrame;
use crate::benchmark_live::{benchmark, BenchmarkReport};

use super::{TournamentReport, rank_tournament};

/// Benchmark each branch against the corpus, then gate + rank. `make_queries`
/// builds fresh query frames for each branch because `benchmark` consumes
/// them. All branches are scored at the same deterministic `now`.
pub fn run_tournament<F>(
    branches: &[EstateBranch],
    expected_ids: &[String],
    make_queries: F,
    now: i64,
) -> TournamentReport
where
    F: Fn() -> Vec<RecallFrame>,
{
    let mut scored: Vec<(String, BenchmarkReport)> = Vec::with_capacity(branches.len());
    for branch in branches {
        let report = benchmark(branch, expected_ids, make_queries(), now);
        scored.push((branch.branch_id.to_string(), report));
    }
    rank_tournament(scored, now)
}

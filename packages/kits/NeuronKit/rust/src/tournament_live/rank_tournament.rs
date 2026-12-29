// tournament_live/rank_tournament.rs
//
// The `rank_tournament` function.

use crate::benchmark_live::BenchmarkReport;

use super::{DisqualificationReason, BranchScore, DisqualifiedBranch, TournamentReport};

/// The pure, deterministic gate-plus-ranking core. Applies the C-13 gate
/// BEFORE ranking, scores survivors by `recall_overlap * mean_reciprocal_rank`,
/// and ranks descending with an ascending-branch-id tie-break for
/// reproducibility. No substrate touch, no clock.
pub fn rank_tournament(scored: Vec<(String, BenchmarkReport)>, now: i64) -> TournamentReport {
    let mut ranking: Vec<BranchScore> = Vec::new();
    let mut disqualified: Vec<DisqualifiedBranch> = Vec::new();

    for (branch_id, report) in scored {
        // Zero-silent-loss gate, BEFORE ranking (C-13): a branch whose
        // benchmark found a missing concept is disqualified, retained with
        // its reason, and never scored or ranked.
        let not_found_count = report.not_found_in_branch.len();
        if not_found_count > 0 {
            disqualified.push(DisqualifiedBranch {
                branch_id,
                reason: DisqualificationReason::SilentLoss { not_found_count },
                report,
            });
            continue;
        }
        let combined = report.recall_overlap * report.mean_reciprocal_rank;
        ranking.push(BranchScore {
            branch_id,
            report,
            combined_score: combined,
        });
    }

    // Descending by combined score; equal scores break by ascending branch
    // id string so the ordering is reproducible.
    ranking.sort_by(|a, b| {
        b.combined_score
            .partial_cmp(&a.combined_score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.branch_id.cmp(&b.branch_id))
    });

    let winner = ranking.first().cloned();
    TournamentReport {
        winner,
        ranking,
        disqualified,
        evaluated_at: now,
    }
}

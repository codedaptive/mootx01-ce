use super::{DisqualifiedCore, PlanOutcome, RankedPlan, RankingResult};

/// Apply the C-13 gate and rank the survivors:
///
/// - a plan with a non-empty `lost` set is disqualified (not ranked);
/// - a survivor's `combined_score` is `recall_overlap * mean_reciprocal_rank`;
/// - survivors sort by `combined_score` descending, ties by `name`
///   ascending, for a reproducible order;
/// - the advisory `winner` is the top survivor's name, or `None`.
pub fn rank(outcomes: &[PlanOutcome]) -> RankingResult {
    let mut rankings: Vec<RankedPlan> = Vec::new();
    let mut disqualified: Vec<DisqualifiedCore> = Vec::new();
    for o in outcomes {
        if o.lost.is_empty() {
            rankings.push(RankedPlan {
                name: o.name.clone(),
                recall_overlap: o.recall_overlap,
                mean_reciprocal_rank: o.mean_reciprocal_rank,
                combined_score: o.recall_overlap * o.mean_reciprocal_rank,
            });
        } else {
            disqualified.push(DisqualifiedCore {
                name: o.name.clone(),
                lost_concepts: o.lost.clone(),
            });
        }
    }
    // Combined score descending; equal scores break by name ascending.
    // `partial_cmp` is safe: combined scores are finite (see the `migration_ranking` module note).
    rankings.sort_by(|a, b| {
        if a.combined_score != b.combined_score {
            b.combined_score
                .partial_cmp(&a.combined_score)
                .expect("combined scores are finite")
        } else {
            a.name.cmp(&b.name)
        }
    });
    let winner = rankings.first().map(|r| r.name.clone());
    RankingResult {
        rankings,
        disqualified,
        winner,
    }
}

//! Test setup for migration_ranking: the string-list and `PlanOutcome` builders.

use super::PlanOutcome;

pub(super) fn s(v: &[&str]) -> Vec<String> {
    v.iter().map(|x| x.to_string()).collect()
}

pub(super) fn outcome(name: &str, overlap: f32, mrr: f32, lost: &[&str]) -> PlanOutcome {
    PlanOutcome {
        name: name.to_string(),
        recall_overlap: overlap,
        mean_reciprocal_rank: mrr,
        lost: s(lost),
    }
}

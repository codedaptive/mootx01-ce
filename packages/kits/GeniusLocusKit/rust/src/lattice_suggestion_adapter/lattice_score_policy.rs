// lattice_suggestion_adapter/lattice_score_policy.rs — LatticeScorePolicy, the
// catalog and thresholds a lattice score must meet.

use lattice_lib::lattice_scoring::{LatticeScoreDisposition, LatticeScoreKind, LatticeScoreResult};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub struct LatticeScorePolicy {
    pub catalog_id: String,
    pub policy_revision: String,
    pub quality_ranks: BTreeMap<String, i64>,
    pub minimum_score_by_profile: BTreeMap<String, f64>,
}
impl LatticeScorePolicy {
    pub fn approves(&self, result: &LatticeScoreResult) -> bool {
        if result.disposition != LatticeScoreDisposition::Scored || result.catalog_id != self.catalog_id
            || !self.quality_ranks.contains_key(&result.policy_profile_id) { return false; }
        let Some(threshold) = self.minimum_score_by_profile.get(&result.policy_profile_id) else { return false; };
        let Some(best) = result.scores.first() else { return false; };
        threshold.is_finite() && (0.0..=1.0).contains(threshold)
            && best.score_kind == LatticeScoreKind::Sigmoid && best.raw_score.is_finite()
            && best.raw_score >= *threshold
    }
}

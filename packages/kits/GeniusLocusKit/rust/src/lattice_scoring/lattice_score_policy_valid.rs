use crate::lattice_suggestion_adapter::LatticeScorePolicy;
use lattice_lib::lattice_scoring::{LatticeLabelCatalog, LatticeScorer};

pub(super) fn lattice_score_policy_valid(scorer: &dyn LatticeScorer, catalog: &LatticeLabelCatalog,
    policy: &LatticeScorePolicy, limit: usize) -> bool {
    (1..=32).contains(&limit) && !catalog.labels.is_empty() && catalog.catalog_id == policy.catalog_id
        && policy.quality_ranks.contains_key(scorer.policy_profile_id())
        && policy.minimum_score_by_profile.contains_key(scorer.policy_profile_id())
}

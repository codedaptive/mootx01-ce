// lattice_scoring/lattice_scorer.rs — LatticeScorer, the trait a score provider implements.

use super::{LatticeScoreRequest, LatticeScoreResult};
use std::collections::BTreeSet;

pub trait LatticeScorer: Send + Sync {
    fn package_id(&self) -> &str;
    fn provider_recipe_id(&self) -> &str;
    fn policy_profile_id(&self) -> &str;
    fn supported_languages(&self) -> BTreeSet<String>;
    fn label_limit(&self) -> usize;
    fn input_limit(&self) -> usize;
    fn score(&self, request: &LatticeScoreRequest) -> Result<LatticeScoreResult, String>;
}

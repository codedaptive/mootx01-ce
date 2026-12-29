use std::collections::BTreeSet;
use lattice_lib::lattice_scoring::{LatticeScore, LatticeScoreKind, LatticeScoreRequest, LatticeScoreResult, LatticeScorer};

pub struct Scorer;
impl LatticeScorer for Scorer {
    fn package_id(&self) -> &str { "fact-off-classifier" }
    fn provider_recipe_id(&self) -> &str { "fact-off-recipe" }
    fn policy_profile_id(&self) -> &str { "test" }
    fn supported_languages(&self) -> BTreeSet<String> { BTreeSet::from(["en".into()]) }
    fn label_limit(&self) -> usize { 14 }
    fn input_limit(&self) -> usize { 4096 }
    fn score(&self, request: &LatticeScoreRequest) -> Result<LatticeScoreResult, String> {
        Ok(LatticeScoreResult::validate(request, self.package_id(), self.provider_recipe_id(), self.policy_profile_id(),
            vec![LatticeScore::new("600", 0.91, LatticeScoreKind::Sigmoid)],
            request.catalog.labels.iter().map(|label| label.label_id.clone()).collect(), false))
    }
}

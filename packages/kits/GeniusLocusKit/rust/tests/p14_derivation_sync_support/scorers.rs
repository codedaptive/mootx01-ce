// The fixture qualifier and lattice scorer, and the lattice catalog and policy
// they score against.

use std::collections::{BTreeMap, BTreeSet};

use fact_extraction_kit::{FactExtractionError, FactQualificationRequest, FactQualificationResult,
    FactQualificationScore, FactQualifier, FactShapeCatalog};
use genius_locus_kit::lattice_suggestion_adapter::LatticeScorePolicy;
use lattice_lib::lattice_scoring::{LatticeLabel, LatticeLabelCatalog, LatticeScore,
    LatticeScoreKind, LatticeScoreRequest, LatticeScoreResult, LatticeScorer};

pub(crate) struct NegativeQualifier;
impl FactQualifier for NegativeQualifier {
    fn package_id(&self) -> &str { "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa" }
    fn provider_recipe_id(&self) -> &str { "p14-classifier-v1" }
    fn task_recipe_id(&self) -> &str { "fact-qualification-shapes-v1" }
    fn qualify(&self, request: &FactQualificationRequest) -> Result<FactQualificationResult, FactExtractionError> {
        Ok(FactQualificationResult { input_identity: request.input_identity(),
            package_id: self.package_id().into(), provider_recipe_id: self.provider_recipe_id().into(),
            catalog_id: FactShapeCatalog::CATALOG_ID.into(), catalog_version: FactShapeCatalog::VERSION,
            catalog_digest: FactShapeCatalog::DIGEST.into(),
            scores: request.labels().iter().map(|label| FactQualificationScore {
                shape_id: label.id.clone(), score: 0.05 }).collect(),
            covered_spans: request.source.request.eligible_source_spans.clone(), truncated: false })
    }
}
pub(crate) struct FilingScorer;
impl LatticeScorer for FilingScorer {
    fn package_id(&self) -> &str { "p14-classifier-package" }
    fn provider_recipe_id(&self) -> &str { "filing-recipe-v1" }
    fn policy_profile_id(&self) -> &str { "qualified-filing-en-v1" }
    fn supported_languages(&self) -> BTreeSet<String> { ["en".into()].into_iter().collect() }
    fn label_limit(&self) -> usize { 14 }
    fn input_limit(&self) -> usize { 4_096 }
    fn score(&self, request: &LatticeScoreRequest) -> Result<LatticeScoreResult, String> {
        Ok(LatticeScoreResult::validate(request, self.package_id(), self.provider_recipe_id(),
            self.policy_profile_id(), vec![LatticeScore::new("600", 0.91, LatticeScoreKind::Sigmoid),
                LatticeScore::new("500", 0.12, LatticeScoreKind::Sigmoid)],
            request.catalog.labels.iter().map(|label| label.label_id.clone()).collect(), false))
    }
}
pub(crate) fn lattice_profile() -> (LatticeLabelCatalog, LatticeScorePolicy) {
    let catalog = LatticeLabelCatalog::new("p14-fdc-catalog", &"a".repeat(64), "en", 1, vec![
        LatticeLabel::new("500", "fdc:500", "Science", vec!["000".into(), "500".into()]),
        LatticeLabel::new("600", "fdc:600", "Technology", vec!["000".into(), "600".into()])]);
    let policy = LatticeScorePolicy { catalog_id: catalog.catalog_id.clone(),
        policy_revision: "filing-v1".into(), quality_ranks: BTreeMap::from([("qualified-filing-en-v1".into(), 1)]),
        minimum_score_by_profile: BTreeMap::from([("qualified-filing-en-v1".into(), 0.85)]) };
    (catalog, policy)
}

// lattice_scoring/lattice_score_result_impl.rs — LatticeScoreResult::validate.

use super::{
    LatticeScore, LatticeScoreCoverage, LatticeScoreDisposition, LatticeScoreKind, LatticeScoreRequest,
    LatticeScoreResult,
};
use std::collections::{BTreeMap, BTreeSet};

impl LatticeScoreResult {
    pub fn validate(request: &LatticeScoreRequest, package_id: &str, provider_recipe_id: &str,
                    policy_profile_id: &str, scores: Vec<LatticeScore>,
                    mut covered_label_ids: Vec<String>, input_truncated: bool) -> Self {
        covered_label_ids.sort();
        let covered: BTreeSet<_> = covered_label_ids.iter().cloned().collect();
        let known: BTreeMap<_, _> = request.catalog.labels.iter()
            .map(|label| (label.code.clone(), label.label_id.clone())).collect();
        let labels: BTreeSet<_> = known.values().cloned().collect();
        let unique: BTreeSet<_> = scores.iter().map(|score| score.code.clone()).collect();
        let valid = !request.text.trim().is_empty() && request.keep > 0 && request.work_budget > 0
            && !scores.is_empty() && scores.len() <= request.work_budget && unique.len() == scores.len()
            && scores.iter().all(|score| known.get(&score.code).is_some_and(|id| covered.contains(id))
                && score.raw_score.is_finite()
                && (score.score_kind != LatticeScoreKind::Sigmoid || (0.0..=1.0).contains(&score.raw_score)))
            && covered.is_subset(&labels);
        let disposition = if !valid { LatticeScoreDisposition::Abstained }
            else if !input_truncated && covered == labels { LatticeScoreDisposition::Scored }
            else { LatticeScoreDisposition::Partial };
        let mut selected = if valid { scores } else { Vec::new() };
        selected.sort_by(|a, b| b.raw_score.total_cmp(&a.raw_score)
            .then_with(|| known.get(&a.code).cmp(&known.get(&b.code))));
        selected.truncate(request.keep);
        Self { source_revision: request.source_revision.clone(), package_id: package_id.into(),
            provider_recipe_id: provider_recipe_id.into(), catalog_id: request.catalog.catalog_id.clone(),
            policy_profile_id: policy_profile_id.into(), scores: selected,
            coverage: LatticeScoreCoverage { requested_labels: request.catalog.labels.len(),
                covered_label_ids, input_truncated }, disposition }
    }
}

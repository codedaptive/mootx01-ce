//! FDC task adapter over the shared physical classifier engine.
use lattice_lib::lattice_scoring::{LatticeScore, LatticeScoreCoverage, LatticeScoreDisposition,
    LatticeScoreKind, LatticeScoreRequest, LatticeScoreResult, LatticeScorer};
use model_runtime_kit::{ClassificationRequest, ModelPackageDescriptor, ModelRuntimeManager,
    RuntimeLabel, RuntimePriority, RuntimeReserveRequest};
use std::{collections::{BTreeMap, BTreeSet}, sync::Arc};
use uuid::Uuid;

pub struct RuntimeLatticeScorer {
    manager: Arc<ModelRuntimeManager>, descriptor: ModelPackageDescriptor,
    provider_recipe_id: String, task_recipe_id: String, policy_profile_id: String,
    owner_id: String, label_limit: usize,
}
impl RuntimeLatticeScorer {
    pub fn new(manager: Arc<ModelRuntimeManager>, descriptor: ModelPackageDescriptor,
               provider_recipe_id: &str, task_recipe_id: &str, policy_profile_id: &str,
               owner_id: &str, label_limit: usize) -> Self {
        Self { manager, descriptor, provider_recipe_id: provider_recipe_id.into(),
            task_recipe_id: task_recipe_id.into(), policy_profile_id: policy_profile_id.into(),
            owner_id: owner_id.into(), label_limit: label_limit.clamp(1, 14) }
    }
}
impl LatticeScorer for RuntimeLatticeScorer {
    fn package_id(&self) -> &str { &self.descriptor.package_id }
    fn provider_recipe_id(&self) -> &str { &self.provider_recipe_id }
    fn policy_profile_id(&self) -> &str { &self.policy_profile_id }
    fn supported_languages(&self) -> BTreeSet<String> { self.descriptor.languages.clone() }
    fn label_limit(&self) -> usize { self.label_limit }
    // This is the complete-source byte bound. Model context tokens are a
    // separate bound enforced by the shared classifier's token windows; label
    // text and special tokens consume context too and cannot be budgeted here.
    fn input_limit(&self) -> usize { self.descriptor.input_limit.min(131_072) }
    fn score(&self, request: &LatticeScoreRequest) -> Result<LatticeScoreResult, String> {
        let blank = |disposition| LatticeScoreResult {
            source_revision: request.source_revision.clone(), package_id: self.package_id().into(),
            provider_recipe_id: self.provider_recipe_id.clone(), catalog_id: request.catalog.catalog_id.clone(),
            policy_profile_id: self.policy_profile_id.clone(), scores: Vec::new(),
            coverage: LatticeScoreCoverage { requested_labels: request.catalog.labels.len(),
                covered_label_ids: Vec::new(), input_truncated: disposition == LatticeScoreDisposition::Partial },
            disposition,
        };
        if !self.descriptor.supported_task_kinds.contains("classification")
            || request.catalog.language != "en" || !self.descriptor.languages.contains("en") {
            return Ok(blank(LatticeScoreDisposition::Unsupported));
        }
        if request.text.len() > self.input_limit() { return Ok(blank(LatticeScoreDisposition::Partial)); }
        if request.work_budget == 0 || request.keep == 0 || request.catalog.labels.is_empty() {
            return Err("invalid filing request".into());
        }
        self.manager.register(self.descriptor.clone()).map_err(|e|e.to_string())?;
        let deadline = crate::now_ms::now_ms() + 60_000;
        let lease = self.manager.reserve(RuntimeReserveRequest { owner_id: self.owner_id.clone(),
            package_id: self.package_id().into(), priority: RuntimePriority::Background,
            request_bytes: 0, deadline_millis: deadline }).map_err(|e|e.to_string())?;
        let result = (|| {
            let session = self.manager.session(self.package_id(), &lease).map_err(|e|e.to_string())?;
            let mut scores = Vec::new(); let mut covered = Vec::new(); let mut truncated = false;
            for labels in request.catalog.labels[..request.catalog.labels.len().min(request.work_budget)]
                .chunks(self.label_limit) {
                let request_id = Uuid::new_v4();
                let runtime = ClassificationRequest { request_id, text: request.text.clone(),
                    labels: labels.iter().map(|label| RuntimeLabel { id: label.label_id.clone(),
                        text: label.descriptive_text.clone() }).collect(), multi_label: true,
                    task_recipe: self.task_recipe_id.clone(), limit: labels.len(), deadline_millis: deadline };
                let output = self.manager.classify(&session, &runtime).map_err(|e|e.to_string())?;
                let expected: BTreeSet<_> = labels.iter().map(|label| label.label_id.clone()).collect();
                let actual: BTreeSet<_> = output.scores.iter().map(|score| score.label_id.clone()).collect();
                if output.request_id != request_id || output.covered_labels != labels.len()
                    || output.scores.len() != labels.len() || actual != expected
                    || output.scores.iter().any(|score| !score.value.is_finite() || !(0.0..=1.0).contains(&score.value)) {
                    truncated = true; continue;
                }
                truncated |= output.truncated;
                if output.truncated { continue; }
                let by_id: BTreeMap<_,_> = labels.iter().map(|label| (label.label_id.as_str(), label.code.as_str())).collect();
                covered.extend(labels.iter().map(|label| label.label_id.clone()));
                scores.extend(output.scores.iter().map(|score| LatticeScore::new(by_id[score.label_id.as_str()],
                    score.value, LatticeScoreKind::Sigmoid)));
            }
            Ok(LatticeScoreResult::validate(request, self.package_id(), &self.provider_recipe_id,
                &self.policy_profile_id, scores, covered, truncated))
        })();
        self.manager.release(&lease);
        result
    }
}

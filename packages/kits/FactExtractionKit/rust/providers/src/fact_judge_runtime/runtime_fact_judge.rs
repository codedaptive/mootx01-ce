use super::{Payload, SCORE_MILLIS, TASK_RECIPE, TRUE_LABEL};
use fact_extraction_kit::{FactExtractionError, FactJudge, FactJudgeCandidate, FactJudgment, FactSourceAccess};
use model_runtime_kit::{
    ClassificationRequest, ModelPackageDescriptor, ModelRuntimeManager, RuntimeClassification, RuntimeFailure, RuntimeLabel,
    RuntimePriority, RuntimeReserveRequest,
};
use model_runtime_kit::protocol::runtime_failure_name;
use std::sync::Arc;

/// A judge whose scores run through `manager`: each score registers the
/// descriptor, leases it for one request, scores and releases, as a finder
/// member's classification does. A runtime refusal (no memory now, a
/// deadline) is `FactExtractionError::Unavailable`, so the source waits rather
/// than failing; any other runtime failure is `InferenceFailed`. Either text
/// is `judge model: ` and the failure's wire name (`inferenceFailed`), as Swift.
pub struct RuntimeFactJudge {
    pub descriptor: ModelPackageDescriptor,
    manager: Arc<ModelRuntimeManager>,
    owner_id: String,
}

impl RuntimeFactJudge {
    pub fn new(descriptor: ModelPackageDescriptor, manager: Arc<ModelRuntimeManager>, owner_id: String) -> Self {
        Self { descriptor, manager, owner_id }
    }
}

impl FactJudge for RuntimeFactJudge {
    /// The on-device verdict: `score`'s confidence. The source's access
    /// posture is not consulted, because nothing leaves the device.
    fn judge(&self, candidate: &FactJudgeCandidate, span_text: &str, _source: &FactSourceAccess)
        -> Result<FactJudgment, FactExtractionError> {
        Ok(FactJudgment::Local { confidence: self.score(candidate, span_text)? })
    }

    /// Unloads the judge's backend if it is idle (`unload_if_idle`), so the
    /// next batch's finders and Tiny find room without unloading each other.
    fn release_model(&self) {
        self.manager.unload_if_idle(&self.descriptor.package_id);
    }
}

impl RuntimeFactJudge {
    /// The judge model's confidence that `candidate` from `span_text` is true,
    /// through the runtime.
    pub fn score(&self, candidate: &FactJudgeCandidate, span_text: &str) -> Result<f64, FactExtractionError> {
        let text = Payload::text(candidate, span_text);
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_millis() as i64;
        let request = ClassificationRequest { request_id: uuid::Uuid::new_v4(), text, labels: vec![RuntimeLabel {
            id: TRUE_LABEL.into(), text: TRUE_LABEL.into() }], multi_label: true, task_recipe: TASK_RECIPE.into(), limit: 1,
            deadline_millis: now.saturating_add(SCORE_MILLIS) };
        let scored = (|| -> Result<RuntimeClassification, RuntimeFailure> {
            self.manager.register(self.descriptor.clone())?;
            let lease = self.manager.reserve(RuntimeReserveRequest { owner_id: self.owner_id.clone(),
                package_id: self.descriptor.package_id.clone(), priority: RuntimePriority::Background,
                request_bytes: request.text.len() as i64, deadline_millis: request.deadline_millis })?;
            let result = self.manager.session(&self.descriptor.package_id, &lease)
                .and_then(|session| self.manager.classify(&session, &request));
            self.manager.release(&lease);
            result
        })();
        let response = match scored {
            Ok(response) => response,
            Err(failure @ (RuntimeFailure::ResourceDenied | RuntimeFailure::DeadlineExceeded | RuntimeFailure::Cancelled
                | RuntimeFailure::UnavailableBackend)) =>
                return Err(FactExtractionError::Unavailable(format!("judge model: {}", runtime_failure_name(&failure)))),
            Err(failure) =>
                return Err(FactExtractionError::InferenceFailed(format!("judge model: {}", runtime_failure_name(&failure)))),
        };
        match response.scores.as_slice() {
            [score] if response.request_id == request.request_id && score.label_id == TRUE_LABEL => Ok(score.value),
            _ => Err(FactExtractionError::InferenceFailed("judge model: incomplete output".into())),
        }
    }
}

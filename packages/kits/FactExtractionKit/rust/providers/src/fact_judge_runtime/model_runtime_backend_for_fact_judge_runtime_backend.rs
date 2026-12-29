use super::{judge_refusal, FactJudgeRuntimeBackend, Payload, TASK_RECIPE, TRUE_LABEL};
use fact_extraction_kit::{FactJudgeCandidate, FactJudgment, FactSourceAccess};
use model_runtime_kit::{
    ClassificationRequest, ModelRuntimeBackend, RuntimeClassification, RuntimeFailure, RuntimeGeneration, RuntimeMemorySample,
    RuntimeScore, StructuredGenerationRequest,
};
use std::sync::atomic::AtomicBool;

impl ModelRuntimeBackend for FactJudgeRuntimeBackend {
    fn classify(&mut self, request: &ClassificationRequest, _cancelled: &AtomicBool) -> Result<RuntimeClassification, RuntimeFailure> {
        let judge = self.judge.as_ref().ok_or(RuntimeFailure::UnavailableBackend)?;
        if request.task_recipe != TASK_RECIPE || request.labels.len() != 1 || request.labels[0].id != TRUE_LABEL {
            return Err(RuntimeFailure::InferenceFailed);
        }
        let payload: Payload = serde_json::from_str(&request.text).map_err(|_| RuntimeFailure::InferenceFailed)?;
        // The backend hosts an on-device judge: its verdict is a confidence. The
        // request carries no source, and nothing the backend runs leaves the device.
        let verdict = judge.judge(&FactJudgeCandidate { template: payload.template, variant: payload.variant, fields: payload.fields },
            &payload.span_text, &FactSourceAccess::LOCAL_ONLY).map_err(|error| judge_refusal(&error).unwrap_or(RuntimeFailure::InferenceFailed))?;
        let FactJudgment::Local { confidence: value } = verdict else { return Err(RuntimeFailure::InferenceFailed) };
        Ok(RuntimeClassification { request_id: request.request_id, scores: vec![RuntimeScore { label_id: TRUE_LABEL.into(), value }],
            covered_labels: 1, truncated: false })
    }

    fn generate(&mut self, _request: &StructuredGenerationRequest, _cancelled: &AtomicBool) -> Result<RuntimeGeneration, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }

    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        RuntimeMemorySample { resident_bytes: None, worker_bytes: None, sampled_at_millis: now_millis }
    }

    fn unload(&mut self) { self.judge = None; }
}

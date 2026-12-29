use super::Backend;
use model_runtime_kit::{
    ClassificationRequest, ModelRuntimeBackend, RuntimeClassification, RuntimeFailure, RuntimeGeneration,
    RuntimeMemorySample, RuntimeScore, StructuredGenerationRequest,
};
use std::sync::atomic::{AtomicBool, Ordering};

impl ModelRuntimeBackend for Backend {
    fn classify(
        &mut self,
        request: &ClassificationRequest,
        cancelled: &AtomicBool,
    ) -> Result<RuntimeClassification, RuntimeFailure> {
        if cancelled.load(Ordering::Acquire) {
            return Err(RuntimeFailure::Cancelled);
        }
        let heads = match self {
            Backend::Selector(s) => s.score_heads(&request.text).map_err(|_| RuntimeFailure::InferenceFailed),
            Backend::Onnx(s) => s.score_heads(&request.text).map_err(|_| RuntimeFailure::InferenceFailed),
        }?;
        let scores = request
            .labels
            .iter()
            .map(|label| {
                let (head, key): (String, String) =
                    serde_json::from_str(&label.id).map_err(|_| RuntimeFailure::InferenceFailed)?;
                Ok(RuntimeScore {
                    label_id: label.id.clone(),
                    value: *heads
                        .get(&head)
                        .and_then(|h| h.get(&key))
                        .ok_or(RuntimeFailure::InferenceFailed)?,
                })
            })
            .collect::<Result<Vec<_>, RuntimeFailure>>()?;
        Ok(RuntimeClassification {
            request_id: request.request_id,
            covered_labels: scores.len(),
            scores,
            truncated: false,
        })
    }
    fn generate(
        &mut self,
        _: &StructuredGenerationRequest,
        _: &AtomicBool,
    ) -> Result<RuntimeGeneration, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }
    fn observed_memory(&self, now_millis: i64) -> RuntimeMemorySample {
        RuntimeMemorySample {
            resident_bytes: None,
            worker_bytes: None,
            sampled_at_millis: now_millis,
        }
    }
    fn unload(&mut self) {
        match self {
            Backend::Selector(s) => s.unload(),
            Backend::Onnx(s) => s.unload(),
        }
    }
}

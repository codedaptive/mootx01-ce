use super::{classification_windows, inference_failure, label_window, prompt_ids, reduce_window_scores, GliclassRuntimeBackend};
use model_runtime_kit::{
    now_millis, ClassificationRequest, ModelRuntimeBackend, RuntimeClassification, RuntimeFailure, RuntimeGeneration,
    RuntimeMemorySample, RuntimeScore, StructuredGenerationRequest,
};
use std::sync::atomic::{AtomicBool, Ordering};

const MAX_TEXT_BYTES: usize = 131_072;

impl ModelRuntimeBackend for GliclassRuntimeBackend {
    fn classify(
        &mut self,
        request: &ClassificationRequest,
        cancelled: &AtomicBool,
    ) -> Result<RuntimeClassification, RuntimeFailure> {
        check(request, cancelled)?;
        if request.labels.is_empty() {
            return Err(RuntimeFailure::ResourceDenied);
        }
        if request.labels.len() > self.shape.label_capacity
            || request.limit == 0
            || request.labels.len() > request.limit
        {
            return Err(RuntimeFailure::RequestLimitExceeded);
        }
        if std::env::var_os("MOOT_NATIVE_FACT_DIAGNOSTICS").is_some(){eprintln!("GLiClass native classify begin bytes={} labels={} class_marker={} text_marker={}",request.text.len(),request.labels.len(),self.tokens.label,self.tokens.separator);}
        if request.text.len()>MAX_TEXT_BYTES {return Err(RuntimeFailure::RequestLimitExceeded);}
        if self.holds_reserved_marker(request) {
            return Err(RuntimeFailure::ReservedMarker);
        }
        let labels: Vec<&str> = request.labels.iter().map(|label| label.text.as_str()).collect();
        let (ids, special) = prompt_ids(&self.tokenizer, &labels, &request.text)?;
        let windows=classification_windows(&ids,&special,self.shape.sequence_length,self.tokens.separator)?;
        let scorer = self.scorer.as_mut().ok_or(RuntimeFailure::UnavailableBackend)?;
        let mut pooled=vec![0.0f64;request.labels.len()];
        for (index,ids) in windows.into_iter().enumerate() {
            check(request, cancelled)?;
            let window = label_window(ids, request.labels.len(), self.tokens.label, self.tokens.separator, self.text_features)?;
            let logits = scorer.logits(&window, cancelled)?;
            check(request, cancelled)?;
            if logits.len() != request.labels.len() || logits.iter().any(|v| !v.is_finite()) {
                return Err(inference_failure(format!("window logits count={}, labels={}", logits.len(), request.labels.len())));
            }
            let probabilities: Vec<f64> = logits
                .iter()
                .map(|&value| 1.0f64 / (1.0 + (-(value as f64) / self.shape.temperature).exp()))
                .collect();
            reduce_window_scores(&mut pooled,&probabilities,&request.labels,index==0)?;
        }
        if std::env::var_os("MOOT_NATIVE_FACT_DIAGNOSTICS").is_some(){eprintln!("GLiClass native classify complete scores={} finite={}",pooled.len(),pooled.iter().all(|v|v.is_finite()));}
        Ok(RuntimeClassification {
            request_id:request.request_id,
            scores:request.labels.iter().zip(pooled).map(|(label,value)|RuntimeScore {
                label_id:label.id.clone(),value }).collect(),
            covered_labels:request.labels.len(),truncated:false,
        })
    }

    fn generate(
        &mut self,
        _request: &StructuredGenerationRequest,
        _cancelled: &AtomicBool,
    ) -> Result<RuntimeGeneration, RuntimeFailure> {
        Err(RuntimeFailure::UnsupportedPackage)
    }

    fn observed_memory(&self, now: i64) -> RuntimeMemorySample {
        RuntimeMemorySample {
            resident_bytes: None,
            worker_bytes: None,
            sampled_at_millis: now,
        }
    }

    fn unload(&mut self) {
        self.scorer = None;
    }
}

impl GliclassRuntimeBackend {
    fn holds_reserved_marker(&self, request: &ClassificationRequest) -> bool {
        let markers = self.tokens.reserved_markers();
        std::iter::once(&request.text)
            .chain(request.labels.iter().map(|label| &label.text))
            .any(|text| markers.iter().any(|marker| text.contains(marker.as_str())))
    }
}

fn check(request: &ClassificationRequest, cancelled: &AtomicBool) -> Result<(), RuntimeFailure> {
    if cancelled.load(Ordering::Acquire) {
        return Err(RuntimeFailure::Cancelled);
    }
    if request.deadline_millis <= now_millis() {
        return Err(RuntimeFailure::DeadlineExceeded);
    }
    Ok(())
}

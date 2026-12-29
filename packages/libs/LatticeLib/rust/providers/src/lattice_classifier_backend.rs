use std::sync::atomic::AtomicBool;

use model_runtime_kit::{
    ClassificationRequest, ModelRuntimeBackend, RuntimeClassification, RuntimeFailure,
    RuntimeGeneration, RuntimeMemorySample, RuntimeScore, StructuredGenerationRequest,
};
use tokenizers::Tokenizer;

use crate::check::check;
use crate::classification_windows::classification_windows_for;
use crate::diagnostics_enabled::diagnostics_enabled;
use crate::inference_failure::inference_failure;
use crate::label_window::label_window;
use crate::lattice_classifier_shape::LatticeClassifierShape;
use crate::lattice_window_scorer::LatticeWindowScorer;
use crate::limits::{LABEL_TOKEN_ID, MAX_TEXT_BYTES, TEXT_TOKEN_ID};
use crate::prompt_ids::prompt_ids;
use crate::reduce_window_scores::reduce_window_scores;
use crate::reserved_marker::reserved_marker;

/// GLiClass classification over a window scorer. Refusals match the Swift
/// `LatticeClassifierBackend`: label count or limit out of range and text over
/// 128 KiB are `ResourceDenied`; a reserved marker is `ReservedMarker`. Each
/// window's logit becomes `sigmoid(logit / temperature)` and each label keeps
/// its maximum over windows. Rust also checks cancellation and the deadline
/// around every window; Swift leaves both to the manager and task cancellation.
pub struct LatticeClassifierBackend {
    pub(crate) scorer: Option<Box<dyn LatticeWindowScorer>>,
    pub(crate) tokenizer: Tokenizer,
    pub(crate) shape: LatticeClassifierShape,
    pub(crate) class_token_id: u32,
    pub(crate) text_token_id: u32,
}

impl LatticeClassifierBackend {
    pub fn with_scorer(
        tokenizer: Tokenizer,
        shape: LatticeClassifierShape,
        scorer: Box<dyn LatticeWindowScorer>,
    ) -> Self {
        Self {
            scorer: Some(scorer),
            tokenizer,
            shape,
            class_token_id: LABEL_TOKEN_ID,
            text_token_id: TEXT_TOKEN_ID,
        }
    }
}

impl ModelRuntimeBackend for LatticeClassifierBackend {
    fn classify(
        &mut self,
        request: &ClassificationRequest,
        cancelled: &AtomicBool,
    ) -> Result<RuntimeClassification, RuntimeFailure> {
        check(request, cancelled)?;
        if request.labels.is_empty()
            || request.labels.len() > self.shape.label_capacity
            || request.limit == 0
            || request.labels.len() > request.limit
        {
            return Err(RuntimeFailure::ResourceDenied);
        }
        if diagnostics_enabled() {
            eprintln!(
                "lattice classifier classify begin bytes={} labels={} class_marker={} text_marker={}",
                request.text.len(),
                request.labels.len(),
                self.class_token_id,
                self.text_token_id
            );
        }
        if request.text.len() > MAX_TEXT_BYTES {
            return Err(RuntimeFailure::ResourceDenied);
        }
        if reserved_marker(&request.text).is_some()
            || request.labels.iter().any(|label| reserved_marker(&label.text).is_some())
        {
            return Err(RuntimeFailure::ReservedMarker);
        }
        let labels: Vec<&str> = request.labels.iter().map(|label| label.text.as_str()).collect();
        let (ids, special) = prompt_ids(&self.tokenizer, &labels, &request.text)?;
        let windows =
            classification_windows_for(&ids, &special, self.shape.sequence_length, self.text_token_id)?;
        let scorer = self.scorer.as_mut().ok_or(RuntimeFailure::UnavailableBackend)?;
        let mut pooled = vec![0.0f64; request.labels.len()];
        for (index, ids) in windows.into_iter().enumerate() {
            check(request, cancelled)?;
            let window = label_window(ids, request.labels.len(), self.class_token_id, self.text_token_id)?;
            let logits = scorer.logits(&window, cancelled)?;
            check(request, cancelled)?;
            if logits.len() != request.labels.len() || logits.iter().any(|v| !v.is_finite()) {
                return Err(inference_failure(format!(
                    "window logits count={}, labels={}",
                    logits.len(),
                    request.labels.len()
                )));
            }
            let probabilities: Vec<f64> = logits
                .iter()
                .map(|&value| 1.0f64 / (1.0 + (-(value as f64) / self.shape.temperature).exp()))
                .collect();
            reduce_window_scores(&mut pooled, &probabilities, &request.labels, index == 0)?;
        }
        if diagnostics_enabled() {
            eprintln!(
                "lattice classifier classify complete scores={} finite={}",
                pooled.len(),
                pooled.iter().all(|v| v.is_finite())
            );
        }
        Ok(RuntimeClassification {
            request_id: request.request_id,
            scores: request
                .labels
                .iter()
                .zip(pooled)
                .map(|(label, value)| RuntimeScore {
                    label_id: label.id.clone(),
                    value,
                })
                .collect(),
            covered_labels: request.labels.len(),
            truncated: false,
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

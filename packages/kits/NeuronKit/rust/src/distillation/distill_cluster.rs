// distillation/distill_cluster.rs
//
// The `distill_cluster` function.

use context_distill_lib::complete_content::ReferenceExpansionLimits;
use substrate_ml::distillation_pipeline::{
    DistillationInput, DistillationOutput, DistillationPipeline, FeatureExtractor,
};
use crate::hmm_feature_extractor::hmm_feature_extractor;

use super::{DistillationLensResult, InjectionDepth};

/// Thin wrapper: calls DistillationPipeline::run_with_rendering() and projects the result.
///
/// `extract_features` is the feature extraction seam. Defaults to
/// `hmm_feature_extractor()` — the production HMM-tagger-backed extractor
/// that produces byte-identical ENT/REL/NUM/TMP features across both ports.
///
/// Pass `Some(DistillationPipeline::default_extractor)` explicitly for tests
/// that exercise the capitalization-heuristic stub without the HMM path.
/// Pass `Some(stub_extractor)` for pure pass-through field tests that need the
/// no-op (empty-feature) path.
///
/// `render_limits` is the caller's reference-expansion bounds, passed to the
/// pipeline unchanged. `Some` renders the complete source-ordered text into
/// `distilled_text` under those limits. `None` skips rendering and leaves
/// `distilled_text` empty. Every other field is the same either way. The lens
/// holds no settings, so the caller always supplies this argument; there is no
/// default.
pub fn distill_cluster(
    input: &DistillationInput,
    extract_features: Option<FeatureExtractor>,
    render_limits: Option<ReferenceExpansionLimits>,
) -> DistillationLensResult {
    // Default to the production HMM extractor (one door for all callers that
    // need semantic features). Test callers pass an explicit extractor.
    let extractor: FeatureExtractor = extract_features.unwrap_or_else(hmm_feature_extractor);
    let output: DistillationOutput =
        DistillationPipeline::run_with_rendering(input, extractor, false, render_limits);

    let injection_depth = InjectionDepth::from_confidence(output.confidence);

    DistillationLensResult {
        distilled_text: output.distilled_text,
        confidence: output.confidence,
        uncertain: output.uncertain,
        snr: output.snr,
        delta_type: output.delta_type,
        succeeded: output.succeeded,
        failure_reason: output.failure_reason,
        injection_depth,
    }
}

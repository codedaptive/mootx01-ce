// distillation_pipeline/distillation_output.rs
//
// `DistillationOutput`: the pipeline's result.

use substrate_types::fingerprint256::Fingerprint256;

use crate::delta_feature_extractor::DeltaType;

/// Output from the five-stage distillation pipeline.
#[derive(Debug, Clone, PartialEq)]
pub struct DistillationOutput {
    /// Complete content rendered in source order by ContextDistillLib.
    /// Empty when rendering is explicitly disabled for fingerprint-only work.
    pub distilled_text: String,
    /// Confidence score conf(F*) ∈ [0, 1].
    pub confidence: f32,
    /// True when conf ∈ [0.4, 0.7): signal to inject with additional provenance.
    pub uncertain: bool,
    /// Cluster SNR at distillation time.
    pub snr: f32,
    /// DeltaType if a delta feature was the dominant contributor; None for static clusters.
    pub delta_type: Option<DeltaType>,
    /// True when a factoid was successfully produced (conf >= 0.4; intra-item
    /// path may bypass the SNR gate).
    pub succeeded: bool,
    /// Human-readable reason for failure when succeeded == false.
    pub failure_reason: Option<String>,
    /// Structural fingerprint for the distilled tier's SynapseKit lane.
    /// OR-reduce of feature_hash(f.value) for each feature f in F*.
    /// Stored in SynapseKit under model_id = "distillation-features-v1".
    /// No embedding model inference — pure Hamming arithmetic.
    pub feature_fingerprint: Fingerprint256,
}

// distillation/distillation_lens_result.rs
//
// The `DistillationLensResult` struct.

use substrate_ml::delta_feature_extractor::DeltaType;

use super::InjectionDepth;

/// NeuronKit-layer result shape. Carries the SubstrateML output plus
/// InjectionDepth, which is computed here from confidence for recipe convenience.
#[derive(Debug, Clone, PartialEq)]
pub struct DistillationLensResult {
    /// Pass-through from DistillationOutput.distilled_text — the SPEC §5
    /// token-economical rendering (zero inline metadata). Empty when the lens
    /// was called with `render_limits` of `None`.
    pub distilled_text: String,
    /// Confidence score conf(F*) ∈ [0, 1].
    pub confidence: f32,
    /// True when conf ∈ [0.4, 0.7): signal to inject with additional provenance.
    pub uncertain: bool,
    /// Cluster SNR at distillation time.
    pub snr: f32,
    /// DeltaType of the dominant feature, if non-static.
    pub delta_type: Option<DeltaType>,
    /// True when a factoid was successfully produced.
    pub succeeded: bool,
    /// Human-readable failure reason when succeeded == false.
    pub failure_reason: Option<String>,
    /// Governs how much provenance context the ARIA layer appends alongside prose.
    pub injection_depth: InjectionDepth,
}

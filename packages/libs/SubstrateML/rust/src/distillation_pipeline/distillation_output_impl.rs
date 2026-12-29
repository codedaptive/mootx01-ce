// distillation_pipeline/distillation_output_impl.rs
//
// Inherent impl of `DistillationOutput`: the failure constructor.

use substrate_types::fingerprint256::Fingerprint256;

use super::DistillationOutput;

impl DistillationOutput {
    /// Construct a failure output with zero fingerprint.
    pub(super) fn failure(snr: f32, reason: impl Into<String>) -> Self {
        Self {
            distilled_text: String::new(),
            confidence: 0.0,
            uncertain: false,
            snr,
            delta_type: None,
            succeeded: false,
            failure_reason: Some(reason.into()),
            feature_fingerprint: Fingerprint256::ZERO,
        }
    }
}

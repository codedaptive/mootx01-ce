// dreaming_decision/contrastive_confidence.rs
//
// The `contrastive_confidence` function.

use std::collections::BTreeMap;

use super::TEMPERATURE;

/// InfoNCE-inspired contrastive confidence in `[0, 1]` (step 3). Positive
/// logit = mean derived reward of the evidence targets; negative logit =
/// `baseline`; two-way softmax at `TEMPERATURE`. No evidence -> 0. The f64 exps
/// are narrowed to f32.
pub fn contrastive_confidence(
    evidence_targets: &[String],
    reward_by_target: &BTreeMap<String, f32>,
    baseline: f32,
) -> f32 {
    if evidence_targets.is_empty() {
        return 0.0;
    }
    let mut sum: f32 = 0.0;
    for target in evidence_targets {
        sum += reward_by_target.get(target).copied().unwrap_or(0.0);
    }
    let mean = sum / evidence_targets.len() as f32;
    let pos = ((mean as f64) / TEMPERATURE).exp();
    let neg = ((baseline as f64) / TEMPERATURE).exp();
    (pos / (pos + neg)) as f32
}

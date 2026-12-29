use super::*;

/// Keep probabilities from the fp16 export's `keep_logit` (keep minus drop):
/// 1 / (1 + exp(-logit)) in f64; a
/// non-finite logit is an inference failure.
pub(super) fn keep_probabilities(keep_logits:&[half::f16]) -> Result<Vec<f64>,RuntimeFailure> {
    if keep_logits.len()!=WINDOW {return Err(RuntimeFailure::InferenceFailed);}
    keep_logits.iter().map(|v| {
        let logit = v.to_f64();
        if !logit.is_finite() { return Err(RuntimeFailure::InferenceFailed); }
        Ok(1.0/(1.0+(-logit).exp()))
    }).collect()
}

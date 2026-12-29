use crate::arctic_selector::sigmoid;
use model_runtime_kit::RuntimeFailure;
use std::ops::Range;

pub(super) fn category_probabilities(logits: &[f32], columns: Range<usize>, temperature: f64)
    -> Result<Vec<f64>, RuntimeFailure> {
    let values = logits.get(columns).ok_or(RuntimeFailure::InferenceFailed)?;
    values.iter().map(|&logit| match logit.is_finite() {
        true => Ok(sigmoid(f64::from(logit) / temperature)),
        false => Err(RuntimeFailure::InferenceFailed),
    }).collect()
}

#[cfg(test)]
#[path = "category_probabilities_tests.rs"]
mod tests;

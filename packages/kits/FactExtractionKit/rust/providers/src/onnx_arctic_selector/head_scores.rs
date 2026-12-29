use crate::arctic_selector::{head_probabilities, ArcticHead};
use model_runtime_kit::RuntimeFailure;
use std::collections::BTreeMap;
use std::ops::Range;

pub(super) fn head_scores(
    logits: &[f32],
    width: usize,
    heads: &[(String, Range<usize>, ArcticHead)],
) -> Result<BTreeMap<String, BTreeMap<String, f64>>, RuntimeFailure> {
    if logits.len() != width {
        return Err(RuntimeFailure::MalformedOutput);
    }
    heads.iter().map(|(name, range, head)| {
        let probabilities =
            head_probabilities(&logits[range.clone()], &head.kind).map_err(|_| RuntimeFailure::MalformedOutput)?;
        Ok((name.clone(), head.labels.iter().cloned().zip(probabilities).collect()))
    }).collect()
}

#[cfg(test)]
#[path = "head_scores_tests.rs"]
mod tests;

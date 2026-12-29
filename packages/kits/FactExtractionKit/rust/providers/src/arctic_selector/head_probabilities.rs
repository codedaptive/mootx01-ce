use super::sigmoid;

pub(crate) fn head_probabilities(logits: &[f32], kind: &str) -> Result<Vec<f64>, String> {
    if logits.is_empty() || logits.iter().any(|v| !v.is_finite()) {
        return Err("invalid selector logits".into());
    }
    if kind == "multilabel" {
        return Ok(logits.iter().map(|&v| sigmoid(f64::from(v))).collect());
    }
    let max = f64::from(logits.iter().copied().fold(f32::NEG_INFINITY, f32::max));
    let exp: Vec<_> = logits.iter().map(|&v| (f64::from(v) - max).exp()).collect();
    let sum: f64 = exp.iter().sum();
    Ok(exp.into_iter().map(|v| v / sum).collect())
}

#[cfg(test)]
#[path = "head_probabilities_tests.rs"]
mod tests;

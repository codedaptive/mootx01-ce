use fact_extraction_kit::FactExtractionError;

pub fn support_probability(scores: &[f64], labels: usize, support_index: usize) -> Result<f64, FactExtractionError> {
    let refusal = || FactExtractionError::InferenceFailed("cross-encoder judge: P(true) is not a probability".into());
    if labels == 0 || labels > scores.len() || support_index >= labels {
        return Err(refusal());
    }
    let columns = &scores[..labels];
    let top = columns.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let exponentials: Vec<f64> = columns.iter().map(|score| (score - top).exp()).collect();
    let p = exponentials[support_index] / exponentials.iter().sum::<f64>();
    if p.is_finite() && (0.0..=1.0).contains(&p) { Ok(p) } else { Err(refusal()) }
}

#[cfg(test)]
#[path = "support_probability_tests.rs"]
mod tests;

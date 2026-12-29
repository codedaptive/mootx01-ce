use super::*;

pub(super) fn probabilities(logits:&[f32]) -> Result<Vec<f64>,RuntimeFailure> {
    if logits.len()!=1024 || logits.iter().any(|v|!v.is_finite()) {return Err(RuntimeFailure::InferenceFailed);}
    Ok(logits.chunks_exact(2).map(|row| {
        let a=row[0] as f64;let b=row[1] as f64;let peak=a.max(b);
        let keep=(b-peak).exp();keep/((a-peak).exp()+keep)
    }).collect())
}

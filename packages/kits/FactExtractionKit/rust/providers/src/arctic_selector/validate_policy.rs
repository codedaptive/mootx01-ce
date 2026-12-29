pub(crate) fn validate_policy(threshold: Option<f64>, top_k: Option<usize>) -> Result<(), String> {
    if threshold.is_some_and(|t| !(t.is_finite() && t > 0.0 && t < 1.0)) || top_k == Some(0) {
        return Err("selector threshold or top_k out of range".into());
    }
    Ok(())
}

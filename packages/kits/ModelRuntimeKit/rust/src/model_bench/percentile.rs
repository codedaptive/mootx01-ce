/// The nearest-rank percentile of `values` (`fraction` in 0..=1); `None` when empty.
pub fn percentile(values: &[f64], fraction: f64) -> Option<f64> {
    if values.is_empty() { return None; }
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let rank = (fraction * sorted.len() as f64).ceil() as usize;
    Some(sorted[rank.clamp(1, sorted.len()) - 1])
}

//! The numeric-column signal (robust z-score) and the median it uses.

use super::DatasetColumnValue;

// MARK: - Private: numeric signal (robust z-score)

/// Build a robust z-score anomaly signal closure for a numeric column.
///
/// `anomaly_signal(x) = |x - median| / (1.4826 × MAD)`
///
/// The 1.4826 constant is the consistency factor making MAD asymptotically
/// consistent with the standard deviation under a normal distribution:
///   `1.4826 ≈ 1 / Φ⁻¹(0.75)`
/// where `Φ⁻¹` is the inverse standard normal CDF (quantile function).
///
/// When `scaled_mad = 0` (constant column), returns 0.0 for every input.
pub(super) fn make_robust_z_score_signal(values: Vec<f64>) -> Box<dyn Fn(&DatasetColumnValue) -> f64> {
    let med = median_f64(&values);
    let deviations: Vec<f64> = values.iter().map(|&x| (x - med).abs()).collect();
    let mad = median_f64(&deviations);

    // MAD consistency factor: 1 / Φ⁻¹(0.75) ≈ 1.4826.
    let mad_scale = 1.4826_f64;
    let scaled_mad = mad_scale * mad;

    if scaled_mad == 0.0 {
        // Zero-variation: no row is distinguishable on this column.
        return Box::new(|_| 0.0);
    }

    Box::new(move |value: &DatasetColumnValue| match value {
        DatasetColumnValue::Numeric(v) => (v - med).abs() / scaled_mad,
        _ => 0.0,
    })
}

// MARK: - Private: median

/// Compute the median of a non-empty f64 slice.
///
/// For even-length arrays: arithmetic mean of the two middle values (f64).
/// For odd-length arrays: the single middle value.
/// The slice is sorted into a local Vec; the caller's data is unchanged.
fn median_f64(values: &[f64]) -> f64 {
    debug_assert!(!values.is_empty(), "median called on empty slice");
    let mut sorted = values.to_vec();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = sorted.len();
    if n % 2 == 0 {
        (sorted[n / 2 - 1] + sorted[n / 2]) / 2.0
    } else {
        sorted[n / 2]
    }
}

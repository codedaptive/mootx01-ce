// nmf_double_frobenius_squared/frobenius_squared.rs
//
// `frobenius_squared`: Frobenius² reconstruction error `Σ (o_ij - (W·H)_ij)²`.

/// Frobenius² reconstruction error `Σ (o_ij - (W·H)_ij)²`.
///
/// Raw Frobenius squared, NOT normalized by m·n and NOT square-rooted.
/// This is the convergence criterion for this variant.
/// `NMFAlternatingLeastSquares` uses `sqrt(Σ d² / (m·n))` (RMS) instead.
pub(crate) fn frobenius_squared(
    o: &[f64],
    rows: usize,
    cols: usize,
    w: &[f64],
    h: &[f64],
    rank: usize,
) -> f64 {
    let mut err = 0.0;
    for i in 0..rows {
        for j in 0..cols {
            let mut prod = 0.0;
            for k in 0..rank {
                prod += w[i * rank + k] * h[k * cols + j];
            }
            let d = o[i * cols + j] - prod;
            err += d * d;
        }
    }
    err
}

// nmf_double_frobenius_squared/mat_mul.rs
//
// `mat_mul`: C = A · B; A is `arows × acols`, B is `brows × bcols`.

/// C = A · B; A is `arows × acols`, B is `brows × bcols`. `acols` must equal `brows`.
pub(super) fn mat_mul(
    a: &[f64],
    arows: usize,
    acols: usize,
    b: &[f64],
    brows: usize,
    bcols: usize,
) -> Vec<f64> {
    assert_eq!(acols, brows, "mat_mul: inner-dim mismatch");
    let mut out = vec![0.0f64; arows * bcols];
    for i in 0..arows {
        for j in 0..bcols {
            let mut sum = 0.0;
            for c in 0..acols {
                sum += a[i * acols + c] * b[c * bcols + j];
            }
            out[i * bcols + j] = sum;
        }
    }
    out
}

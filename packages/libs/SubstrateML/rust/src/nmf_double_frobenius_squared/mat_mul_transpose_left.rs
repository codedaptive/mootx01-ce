// nmf_double_frobenius_squared/mat_mul_transpose_left.rs
//
// `mat_mul_transpose_left`.

// MARK: - Dense linear-algebra helpers (scalar f64)

/// C = Aᵀ · B; A is `arows × acols`, B is `arows × bcols`. Result is `acols × bcols`.
pub(super) fn mat_mul_transpose_left(
    a: &[f64],
    arows: usize,
    acols: usize,
    b: &[f64],
    brows: usize,
    bcols: usize,
) -> Vec<f64> {
    assert_eq!(arows, brows, "mat_mul_transpose_left: inner-dim mismatch");
    let mut out = vec![0.0f64; acols * bcols];
    for i in 0..acols {
        for j in 0..bcols {
            let mut sum = 0.0;
            for r in 0..arows {
                sum += a[r * acols + i] * b[r * bcols + j];
            }
            out[i * bcols + j] = sum;
        }
    }
    out
}

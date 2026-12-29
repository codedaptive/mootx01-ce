// nmf_double_frobenius_squared/mat_mul_transpose_right.rs
//
// `mat_mul_transpose_right`: C = A · Bᵀ; A is `arows × acols`, B is `brows × bcols` (= `brows ×
// acols`).

/// C = A · Bᵀ; A is `arows × acols`, B is `brows × bcols` (= `brows × acols`). Result is `arows × brows`.
pub(super) fn mat_mul_transpose_right(
    a: &[f64],
    arows: usize,
    acols: usize,
    b: &[f64],
    brows: usize,
    bcols: usize,
) -> Vec<f64> {
    assert_eq!(acols, bcols, "mat_mul_transpose_right: inner-dim mismatch");
    let mut out = vec![0.0f64; arows * brows];
    for i in 0..arows {
        for j in 0..brows {
            let mut sum = 0.0;
            for c in 0..acols {
                sum += a[i * acols + c] * b[j * bcols + c];
            }
            out[i * brows + j] = sum;
        }
    }
    out
}

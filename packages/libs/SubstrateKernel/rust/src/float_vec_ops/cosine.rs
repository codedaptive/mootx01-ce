// float_vec_ops/cosine.rs: cosine similarity of L2-normalised slices.

/// Cosine similarity between two L2-normalised float slices.
///
/// For unit vectors, cosine similarity equals the dot product.
/// Callers MUST normalise both inputs with `l2_normalize` before
/// calling this function.
///
/// Panics in debug builds when either input has a norm that deviates
/// from 1.0 by more than 1e-5, catching callers that forgot to
/// normalise. The check is compiled away in release builds.
///
/// Precondition: `a.len() == b.len()`; a mismatch panics in every build.
///
/// Returns cosine similarity, which for unit inputs lies in `[-1.0, 1.0]`
/// up to rounding and the 1e-5 norm tolerance.
#[inline]
pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    // Mismatched lengths panic in release builds too, as in `dot`.
    assert_eq!(a.len(), b.len(),
               "FloatVecOps::cosine: dimension mismatch {} ≠ {}", a.len(), b.len());
    // Debug-only norm check: catch un-normalised inputs early.
    debug_assert!({
        let norm_a: f32 = a.iter().map(|&x| x * x).sum::<f32>().sqrt();
        let norm_b: f32 = b.iter().map(|&x| x * x).sum::<f32>().sqrt();
        (a.is_empty() || (norm_a - 1.0).abs() < 1e-5) &&
        (b.is_empty() || (norm_b - 1.0).abs() < 1e-5)
    }, "FloatVecOps::cosine: inputs must be L2-normalised (call l2_normalize first)");
    // Unit-vector inputs: cosine equals the dot product (same loop as `dot`).
    let mut sum: f32 = 0.0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        sum += x * y;
    }
    sum
}

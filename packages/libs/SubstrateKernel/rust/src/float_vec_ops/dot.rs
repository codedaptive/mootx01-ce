// float_vec_ops/dot.rs: scalar dot product of equal-length slices.

/// Dot product of two equal-length float slices.
///
/// Panics in both debug and release builds if the slices have
/// different lengths (`assert_eq!` is not debug-only). Callers must
/// ensure equal lengths.
///
/// Returns `sum(a[i] * b[i])` over all indices.
#[inline]
pub fn dot(a: &[f32], b: &[f32]) -> f32 {
    // Mismatched lengths must panic in release builds too: the zip below
    // would otherwise silently truncate to the shorter slice.
    assert_eq!(a.len(), b.len(),
               "FloatVecOps::dot: dimension mismatch {} ≠ {}", a.len(), b.len());
    let mut sum: f32 = 0.0;
    for (&x, &y) in a.iter().zip(b.iter()) {
        sum += x * y;
    }
    sum
}

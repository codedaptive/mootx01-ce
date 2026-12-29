// float_vec_ops/l2_norm.rs: scalar Euclidean norm (the bit-identity reference).

/// Euclidean (L2) norm of a float slice.
///
/// Equivalent to `sqrt(sum(x*x for x in v))`.
///
/// Returns `0.0` for an empty input.
#[inline]
pub fn l2_norm(v: &[f32]) -> f32 {
    let mut norm_sq: f32 = 0.0;
    // Accumulation order is fixed so every backend yields the same bits.
    for &x in v {
        norm_sq += x * x;
    }
    norm_sq.sqrt()
}

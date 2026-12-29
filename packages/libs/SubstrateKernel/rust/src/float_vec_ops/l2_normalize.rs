// float_vec_ops/l2_normalize.rs: scalar L2 normalisation (the bit-identity reference).

/// L2-normalise a float vector, returning a unit vector.
///
/// If the input has zero norm (all-zero vector), returns the
/// vector unchanged. This is the "no information" signal: through the
/// dispatch's `float_simhash_project` it projects to `Fingerprint256::ZERO`,
/// because a zero sum sets no sign bit.
///
/// Bit-identity contract: identical IEEE-754 inputs MUST produce
/// identical bit patterns on every backend. The operation sequence is:
///   1. Accumulate sum of squares (scalar loop).
///   2. Guard: if norm_sq <= 0, return v unchanged.
///   3. Compute `inv_norm = 1.0 / norm_sq.sqrt()`, spelled out (see the
///      NOTE on .recip() in float_vec_ops.rs).
///   4. Multiply each element by `inv_norm` in place.
///
/// - The `1.0 / sqrt` form is written out rather than `.recip()`. Rust
///   defines `recip` as `1.0 / self`, so the result is the same; the
///   explicit form matches the numeric contract in float_vec_ops.rs.
#[inline]
pub fn l2_normalize(mut v: Vec<f32>) -> Vec<f32> {
    let mut norm_sq: f32 = 0.0;
    // Step 1: sum of squares.
    for &x in &v {
        norm_sq += x * x;
    }
    // Step 2: zero-vector passthrough — honest no-context signal.
    if norm_sq <= 0.0 {
        return v;
    }
    // Step 3: reciprocal of the L2 norm.
    // Written as `1.0 / sqrt` (the same operation as `.recip()`); see the NOTE in float_vec_ops.rs.
    let inv_norm: f32 = 1.0 / norm_sq.sqrt();
    // Step 4: scale each element in place.
    for x in &mut v {
        *x *= inv_norm;
    }
    v
}

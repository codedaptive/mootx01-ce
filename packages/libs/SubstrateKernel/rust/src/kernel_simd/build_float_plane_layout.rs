// `build_float_plane_layout`: the ±1 plane layout for the vertical float projection.

use super::*;

/// Builds the ±1 plane layout for the vertical SIMD float projection. It is
/// built once per batch. Group `g` covers hyperplanes `4g..4g+4`, one per lane,
/// and coordinate `i` sits at index `g * dim + i`, so the inner loop reads one
/// `f32x4` of plane signs per coordinate. A set sign bit is +1.0 and a clear
/// bit is -1.0, the same convention as the scalar `float_simhash_project`.
///
/// Makes the same `sign_bits` length check as `float_simhash_project`, so an
/// undersized plane set fails with the same message.
pub(super) fn build_float_plane_layout(planes: &FloatSimHashPlanes) -> Vec<f32x4> {
    let dim = planes.dim;
    // 256 planes of `dim` sign bits each, packed plane-major, rounded up to
    // whole u64 words (the same count `float_simhash_project` requires).
    let expected_words = (256 * dim + 63) / 64;
    assert!(
        planes.sign_bits.len() >= expected_words,
        "FloatSimHashPlanes::sign_bits too short: need {} words, got {}",
        expected_words,
        planes.sign_bits.len()
    );
    let mut layout = Vec::with_capacity(64 * dim);
    for g in 0..64 {
        for i in 0..dim {
            let mut lanes = [0.0f32; 4];
            for (l, lane) in lanes.iter_mut().enumerate() {
                let bit_index = (4 * g + l) * dim + i;
                let is_positive =
                    (planes.sign_bits[bit_index >> 6] >> (bit_index & 63)) & 1 == 1;
                *lane = if is_positive { 1.0 } else { -1.0 };
            }
            layout.push(f32x4::from_array(lanes));
        }
    }
    layout
}

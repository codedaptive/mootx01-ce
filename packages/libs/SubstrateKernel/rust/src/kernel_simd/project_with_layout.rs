// `project_with_layout`: one vector's float SimHash over a prebuilt plane layout.

use super::*;

/// Projects one non-empty vector against a layout from
/// `build_float_plane_layout`. Lane `l` of group `g` is the accumulator for
/// hyperplane `4g + l`. It adds `plane * vector[i]` over `i` in ascending
/// order, the same sequence of f32 multiplies and adds as the scalar
/// projection, so every sum is bit-identical. The multiply and add are
/// separate operations; Rust does not fuse them into an FMA by default.
/// Bit `k` is set when hyperplane `k`'s sum is strictly greater than 0.0.
pub(super) fn project_with_layout(vector: &[f32], layout: &[f32x4]) -> Fingerprint256 {
    let dim = vector.len();
    let mut blocks = [0u64; 4];
    for g in 0..64 {
        let mut acc = f32x4::splat(0.0);
        for (i, &component) in vector.iter().enumerate() {
            acc += layout[g * dim + i] * f32x4::splat(component);
        }
        for (l, &sum) in acc.to_array().iter().enumerate() {
            if sum > 0.0 {
                let k = 4 * g + l;
                blocks[k / 64] |= 1u64 << (k % 64);
            }
        }
    }
    Fingerprint256::new(blocks[0], blocks[1], blocks[2], blocks[3])
}

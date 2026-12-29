// Inherent impl of `SimdKernel`: the constructor and the `hd256` helper.

use super::*;

impl SimdKernel {
    /// Constructs the stateless SIMD kernel.
    pub fn new() -> Self { Self }

    /// Hamming distance between two fingerprints: one u64x4 XOR, then
    /// the four lane popcounts summed. `#[inline(always)]` keeps
    /// `hamming_distance_256` from adding a call frame around it.
    #[inline(always)]
    pub(super) fn hd256(a: &Fingerprint256, b: &Fingerprint256) -> u32 {
        let av = u64x4::from_array([a.block0, a.block1, a.block2, a.block3]);
        let bv = u64x4::from_array([b.block0, b.block1, b.block2, b.block3]);
        let x = (av ^ bv).to_array();
        x[0].count_ones() + x[1].count_ones()
            + x[2].count_ones() + x[3].count_ones()
    }
}

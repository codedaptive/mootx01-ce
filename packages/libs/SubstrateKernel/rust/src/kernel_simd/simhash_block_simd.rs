// `simhash_block_simd`: one 64-bit SimHash block over a packed family.

use super::*;
use super::packed_family::PackedFamily;

/// One 64-bit SimHash block over the packed family. The outer loop
/// covers the 16 groups of 4 hyperplanes. The inner loop walks the
/// input words, ANDing each word with one group's positive and
/// negative masks. The final per-lane comparison sets bit `4 * g + lane`
/// when the positive count exceeds the negative count.
#[inline(always)]
pub(super) fn simhash_block_simd(input: &[u64], packed: &PackedFamily) -> u64 {
    debug_assert_eq!(input.len(), packed.word_count,
                     "input must match family word count");
    let mut result: u64 = 0;
    for g in 0..16 {
        let mut pos4 = [0u32; 4];
        let mut neg4 = [0u32; 4];
        for i in 0..packed.word_count {
            let v_i = u64x4::splat(input[i]);
            let idx = g * packed.word_count + i;
            let pos_and = (v_i & packed.positive[idx]).to_array();
            let neg_and = (v_i & packed.negative[idx]).to_array();
            pos4[0] = pos4[0].wrapping_add(pos_and[0].count_ones());
            pos4[1] = pos4[1].wrapping_add(pos_and[1].count_ones());
            pos4[2] = pos4[2].wrapping_add(pos_and[2].count_ones());
            pos4[3] = pos4[3].wrapping_add(pos_and[3].count_ones());
            neg4[0] = neg4[0].wrapping_add(neg_and[0].count_ones());
            neg4[1] = neg4[1].wrapping_add(neg_and[1].count_ones());
            neg4[2] = neg4[2].wrapping_add(neg_and[2].count_ones());
            neg4[3] = neg4[3].wrapping_add(neg_and[3].count_ones());
        }
        // Lane-wise sign comparison + bit-set. Matches scalar
        // Hyperplane::sign contract: strict greater-than (ties
        // resolve to false).
        let base = 4 * g;
        if pos4[0] > neg4[0] { result |= 1u64 << (base + 0); }
        if pos4[1] > neg4[1] { result |= 1u64 << (base + 1); }
        if pos4[2] > neg4[2] { result |= 1u64 << (base + 2); }
        if pos4[3] > neg4[3] { result |= 1u64 << (base + 3); }
    }
    result
}

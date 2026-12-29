// `avx512_hamming_distance_batch`: one probe against N candidates, 8 per VPOPCNTQ pass.

use super::*;

/// Bulk Hamming distance: one probe vs N candidates, 8 at a time.
///
/// Main loop (8 candidates per iteration):
///   1. Gather `candidate.block_j` for j ∈ {0,1,2,3} across 8
///      candidates into four 512-bit registers (8 i64 lanes each).
///   2. XOR each block register with the probe's block (broadcast).
///   3. Apply VPOPCNTQ to each block XOR register.
///   4. Sum the four block-popcount registers lane-wise.
///   5. Store 8 i64 distances from the 512-bit total register.
///
/// Tail (fewer than 8 remaining): scalar XOR + `count_ones`.
///
/// Bit-identical to a scalar loop because XOR and VPOPCNTQ are exact
/// integer operations (see function-level doc on `avx512_hamming_distance_256`).
/// The tail path uses the scalar algorithm directly.
///
/// # Safety
/// Same as `avx512_hamming_distance_256`.
#[target_feature(enable = "avx512f,avx512vpopcntdq")]
pub(super) unsafe fn avx512_hamming_distance_batch(
    probe: &Fingerprint256,
    candidates: &[Fingerprint256],
    out: &mut [u32],
) {
    use std::arch::x86_64::{
        __m512i,
        _mm512_set1_epi64,
        _mm512_set_epi64,
        _mm512_xor_epi64,
        _mm512_popcnt_epi64,
        _mm512_add_epi64,
        _mm512_storeu_si512,
    };

    // SAFETY: the caller has checked avx512f + avx512vpopcntdq via
    // Avx512HammingKernel::has_avx512_vpopcntdq(). Lanes are built by value
    // (_mm512_set1_epi64 / _mm512_set_epi64); the only raw store targets a
    // local 64-byte buffer, so no caller memory is written through a pointer.
    //
    // Broadcast each probe block to all 8 lanes of a __m512i. These
    // four registers stay in AVX-512 registers for the entire candidate
    // scan, so the probe is not re-broadcast per candidate.
    let p0 = _mm512_set1_epi64(probe.block0 as i64);
    let p1 = _mm512_set1_epi64(probe.block1 as i64);
    let p2 = _mm512_set1_epi64(probe.block2 as i64);
    let p3 = _mm512_set1_epi64(probe.block3 as i64);

    let n = candidates.len();
    let mut i = 0usize;

    // ── Main loop: 8 candidates per AVX-512 iteration ──────────────
    while i + 8 <= n {
        let c = &candidates[i..];

        // Gather block0 of candidates[i..i+8] into one __m512i.
        // _mm512_set_epi64(e7, e6, e5, e4, e3, e2, e1, e0):
        // e0 → lane 0 (= candidates[i+0].block0), ..., e7 → lane 7.
        // Lanes are gathered from 8 scattered fields with set. A
        // transposed SoA layout would allow a single vmovdqu64 load per
        // block; this kernel does not use one.
        let c0 = _mm512_set_epi64(
            c[7].block0 as i64, c[6].block0 as i64,
            c[5].block0 as i64, c[4].block0 as i64,
            c[3].block0 as i64, c[2].block0 as i64,
            c[1].block0 as i64, c[0].block0 as i64,
        );
        let c1 = _mm512_set_epi64(
            c[7].block1 as i64, c[6].block1 as i64,
            c[5].block1 as i64, c[4].block1 as i64,
            c[3].block1 as i64, c[2].block1 as i64,
            c[1].block1 as i64, c[0].block1 as i64,
        );
        let c2 = _mm512_set_epi64(
            c[7].block2 as i64, c[6].block2 as i64,
            c[5].block2 as i64, c[4].block2 as i64,
            c[3].block2 as i64, c[2].block2 as i64,
            c[1].block2 as i64, c[0].block2 as i64,
        );
        let c3 = _mm512_set_epi64(
            c[7].block3 as i64, c[6].block3 as i64,
            c[5].block3 as i64, c[4].block3 as i64,
            c[3].block3 as i64, c[2].block3 as i64,
            c[1].block3 as i64, c[0].block3 as i64,
        );

        // XOR each block register with the broadcasted probe block.
        let x0 = _mm512_xor_epi64(c0, p0);
        let x1 = _mm512_xor_epi64(c1, p1);
        let x2 = _mm512_xor_epi64(c2, p2);
        let x3 = _mm512_xor_epi64(c3, p3);

        // VPOPCNTQ on each block's XOR → 8 per-candidate bit-counts
        // for that block. Each lane holds the number of differing bits
        // in one candidate's corresponding block (0 to 64).
        let pop0 = _mm512_popcnt_epi64(x0);
        let pop1 = _mm512_popcnt_epi64(x1);
        let pop2 = _mm512_popcnt_epi64(x2);
        let pop3 = _mm512_popcnt_epi64(x3);

        // Sum the four per-block popcounts lane-wise. Each lane of
        // `total` now holds the full 256-bit Hamming distance for one
        // candidate (0 to 256).
        let total = _mm512_add_epi64(
            _mm512_add_epi64(pop0, pop1),
            _mm512_add_epi64(pop2, pop3),
        );

        // Store all 8 i64 distance values from the 512-bit register.
        // popcount(256 bits) ≤ 256, which fits trivially in u32.
        // The i64 → u32 cast is lossless for all valid inputs.
        // Cast to *mut __m512i per the stdarch signature.
        let mut buf = [0i64; 8];
        _mm512_storeu_si512(buf.as_mut_ptr() as *mut __m512i, total);
        for j in 0..8 {
            out[i + j] = buf[j] as u32;
        }

        i += 8;
    }

    // ── Tail: fewer than 8 remaining candidates ─────────────────────
    // Scalar XOR + count_ones for the remainder. Bit-identical to the
    // main loop by algorithm equivalence; avoids padding complexity.
    while i < n {
        let c = &candidates[i];
        out[i] = (probe.block0 ^ c.block0).count_ones()
               + (probe.block1 ^ c.block1).count_ones()
               + (probe.block2 ^ c.block2).count_ones()
               + (probe.block3 ^ c.block3).count_ones();
        i += 1;
    }
}

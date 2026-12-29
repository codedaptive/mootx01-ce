// `avx512_hamming_distance_256`: single-pair Hamming distance via VPOPCNTQ.

use super::*;

/// Single-pair Hamming distance via VPOPCNTQ.
///
/// Packs the four XOR-ed blocks into the lower 4 lanes of a 512-bit
/// register (upper 4 lanes = 0, contributing 0 to the final sum),
/// applies `_mm512_popcnt_epi64` (VPOPCNTQ), stores all 8 lanes,
/// and sums the first four.
///
/// Bit-identical to `(a ^ b).popcount()` in `ScalarKernel`:
/// - XOR is exact integer arithmetic (no rounding, no approximation).
/// - VPOPCNTQ is the exact bit-count of a 64-bit integer, identical
///   to Rust's `u64::count_ones()` by Intel specification.
/// - Integer addition is exact.
///
/// # Safety
/// Caller MUST verify `avx512f` + `avx512vpopcntdq` via
/// `Avx512HammingKernel::has_avx512_vpopcntdq()` before calling.
#[target_feature(enable = "avx512f,avx512vpopcntdq")]
pub(super) unsafe fn avx512_hamming_distance_256(a: &Fingerprint256, b: &Fingerprint256) -> u32 {
    use std::arch::x86_64::{
        __m512i,
        _mm512_set_epi64,
        _mm512_popcnt_epi64,
        _mm512_storeu_si512,
    };

    // SAFETY: the caller has checked avx512f + avx512vpopcntdq via
    // Avx512HammingKernel::has_avx512_vpopcntdq(). Every intrinsic below
    // needs those two features and nothing else; the only raw store targets
    // a local 64-byte buffer.
    //
    // Scalar XOR — exact, no rounding. Same bits as scalar kernel.
    let x0 = (a.block0 ^ b.block0) as i64;
    let x1 = (a.block1 ^ b.block1) as i64;
    let x2 = (a.block2 ^ b.block2) as i64;
    let x3 = (a.block3 ^ b.block3) as i64;

    // _mm512_set_epi64(e7, e6, e5, e4, e3, e2, e1, e0):
    // Intel intrinsic arg order is highest-lane first, so e0 maps to
    // lane 0 (the lowest-addressed element). We load XOR results into
    // lanes 0-3 and fill lanes 4-7 with 0 so their VPOPCNTQ results
    // are 0 and contribute nothing to the horizontal sum.
    let v = _mm512_set_epi64(0i64, 0i64, 0i64, 0i64, x3, x2, x1, x0);

    // VPOPCNTQ: count set bits independently in each of the 8 × 64-bit
    // lanes. Lanes 0-3 carry the XOR results; lanes 4-7 are 0 → popcount 0.
    let p = _mm512_popcnt_epi64(v);

    // Store all 8 lanes to a local [i64; 8] buffer (512 bits = 64 bytes,
    // which the buffer provides). Cast to *mut __m512i to match the
    // stdarch intrinsic signature. _mm512_storeu_si512 writes
    // raw bytes, so the buffer layout is unaffected by the pointer cast type.
    // Sum only lanes 0-3; lanes 4-7 are 0 and don't change the result.
    let mut buf = [0i64; 8];
    _mm512_storeu_si512(buf.as_mut_ptr() as *mut __m512i, p);
    (buf[0] + buf[1] + buf[2] + buf[3]) as u32
}

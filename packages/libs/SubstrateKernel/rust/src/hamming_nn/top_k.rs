// hamming_nn/top_k.rs: reference top-K Hamming-NN, and notes on the vectorised and GPU backends.

use std::collections::BinaryHeap;

use substrate_types::fingerprint256::Fingerprint256;
use substrate_types::hamming;

use super::{initial_heap_capacity, HammingNNHit};

/// Reference top-K Hamming-NN over a candidate iterator.
///
/// `candidates` yields `(row_id, fingerprint)` pairs. The function does
/// not read a bit-sliced store itself; cookbook § 4.1 (I-18) describes
/// the layout such a store would use.
///
/// `blocks` is a bitmask of the `hamming::BLOCK_0` through
/// `hamming::BLOCK_3` constants. Pass `hamming::ALL_BLOCKS` for the full
/// 256-bit distance. Returns at most `k` hits, sorted ascending by
/// (distance, row_id).
///
/// # Panics
///
/// Panics if `k` is zero.
pub fn top_k<I>(
    anchor: &Fingerprint256,
    candidates: I,
    k: usize,
    blocks: u8,
) -> Vec<HammingNNHit>
where
    I: IntoIterator<Item = (u128, Fingerprint256)>,
{
    assert!(k > 0, "k must be positive");

    // Keep the best k hits in a max-heap ordered by (distance, row_id).
    // Reserve by the iterator's lower bound rather than k for fewer candidates.
    let iter = candidates.into_iter();
    let mut heap: BinaryHeap<HammingNNHit> = BinaryHeap::with_capacity(initial_heap_capacity(k, iter.size_hint().0));

    for (row_id, fingerprint) in iter {
        let d = hamming::distance(anchor, &fingerprint, blocks);
        let new_hit = HammingNNHit { row_id, distance: d };
        if heap.len() < k {
            heap.push(new_hit);
        } else if let Some(&worst) = heap.peek() {
            // Evict the worst retained hit when the new one is strictly
            // better by the same (distance, row_id) ordering used for
            // the final sort. `new_hit < worst` via Ord means lower
            // distance, or same distance with lower row_id.
            if new_hit < worst {
                heap.pop();
                heap.push(new_hit);
            }
        }
    }

    let mut result: Vec<HammingNNHit> = heap.into_sorted_vec();
    // into_sorted_vec returns ascending by Ord: (distance ASC, row_id ASC).
    result.truncate(k);
    result
}

// Batched / vectorized hot-path
//
// The reference implementation above (`top_k`) is correct and clear.
// A vectorized bulk variant exists in `kernel_avx512.rs` for x86_64:
//
//   1. Broadcast the anchor's four 64-bit blocks across the eight
//      lanes of four __m512i registers (one register per block).
//   2. For each group of 8 candidates, collect the candidates' block_j
//      words into one __m512i (8 lanes) and XOR with the anchor's
//      broadcast block_j via _mm512_xor_epi64.
//   3. Per-lane popcount via _mm512_popcnt_epi64 (VPOPCNTQ instruction,
//      requires avx512vpopcntdq). Four VPOPCNTQ calls per 8 candidates.
//   4. Sum the four block popcounts per candidate lane with
//      _mm512_add_epi64. Store 8 distances.
//   5. Top-K via a max-heap over (distance, candidate index). That is
//      the tie-break ScalarKernel uses, not the row_id tie-break in
//      this file.
//
// That backend (`Avx512HammingKernel` in `kernel_avx512.rs`) is returned by
// `PortableKernel::of_kind(KernelKind::Avx512)` only with avx512f +
// avx512vpopcntdq; other hosts receive ScalarKernel. It is NOT selected by
// `PortableKernel::for_current_platform()`. Scalar remains the oracle;
// default selection requires a measurement on AVX-512 VPOPCNTDQ hardware.
//
// Backends are required to match `ScalarKernel`, not this file's
// `top_k`, and the two break ties differently (see the tie-break note
// in hamming_nn.rs). The cookbook § 18.2 harness gate checks backends against
// canonical CRCs. Distances in `Avx512HammingKernel` are exact integer
// work (XOR and per-lane popcount), so they equal the scalar distances.
// Its top-K selection is a separate phase.

// GPU implementation
//
// A Metal kernel for Hamming-NN is at
// docs/validation/substrate_math_performance/metal/glref-metal-hamming_nn.metal.
// This crate does not compile it. No CUDA or SPIR-V/Vulkan backend
// exists in this crate.

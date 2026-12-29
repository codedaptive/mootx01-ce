// `SubstrateKernel` for `Avx512HammingKernel`: CPUID-guarded Hamming methods,
// scalar for the rest.

use super::*;
use super::avx512_hamming_distance_256::avx512_hamming_distance_256;
use super::avx512_hamming_distance_batch::avx512_hamming_distance_batch;

impl SubstrateKernel for Avx512HammingKernel {
    /// Returns the Hamming-family label `KernelKind::Avx512`. Through
    /// `of_kind`, this means the AVX-512 Hamming path is live. Direct
    /// construction retains this label even on the guarded scalar path.
    fn kind(&self) -> KernelKind { KernelKind::Avx512 }

    /// Popcount of a single u64. No AVX-512 benefit for a single word;
    /// delegates to the scalar `count_ones()`.
    fn popcount64(&self, x: u64) -> u32 {
        x.count_ones()
    }

    /// Hamming distance between two 256-bit fingerprints.
    ///
    /// On hosts with AVX-512F + VPOPCNTDQ: packs the four XOR blocks
    /// into the lower half of a 512-bit register, applies VPOPCNTQ,
    /// and sums the lane counts. See `avx512_hamming_distance_256`.
    ///
    /// On hosts without the feature: scalar XOR + `count_ones` for
    /// each of the 4 × 64-bit blocks. Bit-identical to the VPOPCNTQ
    /// path by algorithm construction.
    fn hamming_distance_256(&self, a: &Fingerprint256, b: &Fingerprint256) -> u32 {
        if Self::has_avx512_vpopcntdq() {
            // SAFETY: has_avx512_vpopcntdq() confirmed avx512f +
            // avx512vpopcntdq are available on this CPU.
            unsafe { avx512_hamming_distance_256(a, b) }
        } else {
            // Scalar fallback — bit-identical to the VPOPCNTQ path.
            a.zip4(b, |x, y| x ^ y).popcount()
        }
    }

    /// Batch Hamming distance: probe vs every candidate.
    ///
    /// On hosts with AVX-512F + VPOPCNTDQ: processes 8 candidates per
    /// SIMD iteration using the bulk VPOPCNTQ kernel. The tail (< 8
    /// remaining candidates) uses scalar. See `avx512_hamming_distance_batch`.
    ///
    /// On hosts without the feature: scalar loop (same as
    /// `SubstrateKernel` default, but inlined here to avoid the
    /// double-dispatch cost of calling the trait default which calls
    /// `hamming_distance_256`).
    fn hamming_distance_batch(&self,
                              probe: &Fingerprint256,
                              candidates: &[Fingerprint256],
                              out: &mut [u32]) {
        debug_assert_eq!(candidates.len(), out.len(),
            "hamming_distance_batch: candidates and out must be the same length");
        if Self::has_avx512_vpopcntdq() {
            // SAFETY: has_avx512_vpopcntdq() confirmed avx512f +
            // avx512vpopcntdq are available on this CPU.
            unsafe { avx512_hamming_distance_batch(probe, candidates, out) }
        } else {
            // Scalar fallback, same result as the trait default.
            for (i, cand) in candidates.iter().enumerate() {
                out[i] = (probe.block0 ^ cand.block0).count_ones()
                       + (probe.block1 ^ cand.block1).count_ones()
                       + (probe.block2 ^ cand.block2).count_ones()
                       + (probe.block3 ^ cand.block3).count_ones();
            }
        }
    }

    /// Top-K Hamming-NN using the AVX-512 batch distance engine.
    ///
    /// Two-phase approach:
    ///   1. Compute all N distances via `hamming_distance_batch` (the
    ///      AVX-512 hot path when the feature is available).
    ///   2. Select the K nearest using the same heap algorithm as
    ///      `ScalarKernel` — same tie-break (distance ASC, index ASC).
    ///
    /// Bit-identical to `ScalarKernel::hamming_top_k` by construction:
    ///   - Distances are identical (VPOPCNTQ = count_ones for each lane).
    ///   - Heap algorithm and tie-break are identical.
    ///
    /// Allocates one `distances` vec of length N (4 bytes per candidate).
    /// The distance phase and the selection phase are separate, so each
    /// can be checked against `ScalarKernel` on its own.
    fn hamming_top_k(&self,
                     probe: &Fingerprint256,
                     candidates: &[Fingerprint256],
                     k: usize) -> Vec<(usize, u32)> {
        if k == 0 || candidates.is_empty() { return Vec::new(); }

        // Phase 1: vectorized bulk distance computation.
        let mut distances = vec![0u32; candidates.len()];
        self.hamming_distance_batch(probe, candidates, &mut distances);

        // Phase 2: heap-based top-K, same algorithm + tie-break as
        // ScalarKernel (distance ASC, index ASC on equal distances).
        // BinaryHeap evicts the largest (distance, index) tuple for a better
        // candidate. Reserve no more than the candidate count, even for large k.
        use std::collections::BinaryHeap;
        let mut heap: BinaryHeap<(u32, usize)> = BinaryHeap::with_capacity(k.min(candidates.len()));
        for (idx, &d) in distances.iter().enumerate() {
            if heap.len() < k {
                heap.push((d, idx));
            } else if let Some(&top) = heap.peek() {
                if (d, idx) < top {
                    heap.pop();
                    heap.push((d, idx));
                }
            }
        }
        // into_sorted_vec returns ascending by Ord → (distance ASC, index ASC).
        // Re-pair as (idx, distance) to match the trait's return shape.
        heap.into_sorted_vec()
            .into_iter()
            .map(|(d, idx)| (idx, d))
            .collect()
    }

    /// OR-reduce: scalar fallback. This backend specialises Hamming-NN;
    /// OR-reduce is not on the AVX-512 critical path.
    fn or_reduce_256(&self, fingerprints: &[Fingerprint256]) -> Fingerprint256 {
        Fingerprint256::reduce4(fingerprints.iter().copied(), |x, y| x | y)
    }

    /// SimHash block: scalar fallback. Not on the AVX-512 critical path.
    fn simhash_block(&self, input: &[u64], family: &HyperplaneFamily) -> u64 {
        substrate_types::simhash::block(input, family)
    }
}

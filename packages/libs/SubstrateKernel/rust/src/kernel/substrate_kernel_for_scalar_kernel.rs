// `SubstrateKernel` for `ScalarKernel`: the scalar reference implementation.

use super::*;

impl SubstrateKernel for ScalarKernel {
    fn kind(&self) -> KernelKind { KernelKind::Scalar }

    fn popcount64(&self, x: u64) -> u32 {
        x.count_ones()
    }

    fn hamming_distance_256(&self, a: &Fingerprint256, b: &Fingerprint256) -> u32 {
        a.zip4(b, |x, y| x ^ y).popcount()
    }

    fn or_reduce_256(&self, fingerprints: &[Fingerprint256]) -> Fingerprint256 {
        Fingerprint256::reduce4(fingerprints.iter().copied(), |x, y| x | y)
    }

    fn hamming_top_k(&self, probe: &Fingerprint256,
                     candidates: &[Fingerprint256],
                     k: usize) -> Vec<(usize, u32)> {
        // Heap-based top-K. Maintains a max-heap of size k keyed on (distance, index),
        // so ties break by candidate index ascending. O(N log k) instead of O(N log N).
        //
        // The heap yields the same sorted-ascending top-K as a full sort;
        // `hamming_top_k_equals_full_sort_prefix` in kernel/tests.rs checks this.
        // The cross-port CRC vector (hamming_nn.json, output_crc32 0xeac615f1)
        // covers `hamming_nn::top_k`, not this method; it is pinned by
        // tests/hamming_nn_conformance_vector.rs.
        use std::collections::BinaryHeap;
        if k == 0 { return Vec::new(); }
        // BinaryHeap is a max-heap keyed by (distance, index); the largest
        // tuple is evicted when a better candidate arrives. Reserve no more
        // than the candidate count, even when k is larger.
        let mut heap: BinaryHeap<(u32, usize)> = BinaryHeap::with_capacity(k.min(candidates.len()));
        for (idx, fp) in candidates.iter().enumerate() {
            let d = self.hamming_distance_256(probe, fp);
            if heap.len() < k {
                heap.push((d, idx));
            } else if let Some(&top) = heap.peek() {
                if (d, idx) < top {
                    heap.pop();
                    heap.push((d, idx));
                }
            }
        }
        // into_sorted_vec returns ascending by Ord — exactly the
        // result order we want (distance ascending, index ascending
        // on ties). Then re-pair as (idx, distance) for the public
        // return shape.
        heap.into_sorted_vec()
            .into_iter()
            .map(|(d, idx)| (idx, d))
            .collect()
    }

    fn simhash_block(&self, input: &[u64], family: &HyperplaneFamily) -> u64 {
        substrate_types::simhash::block(input, family)
    }
}

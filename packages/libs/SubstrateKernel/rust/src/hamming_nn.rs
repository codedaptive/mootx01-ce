// hamming_nn.rs
//
// Top-K Hamming nearest-neighbor search per cookbook § 8.2.
//
// Brute-force exact NN over fingerprints. For a 1M-row estate at
// 32 bytes per fingerprint, the working set is 32 MB, and cookbook
// § 17.5 gives a full-scan floor of about 500 µs at LPDDR5 bandwidth.
// Top-K selection uses a small max-heap; the § 17.1 hot-path budget
// applies to this scan.
//
// The structure here is deliberate:
//
//   1. A candidate iterator supplied by the caller.
//   2. For each candidate, compute the Hamming distance with
//      `substrate_types::hamming::distance`. This function does not go
//      through the SubstrateKernel dispatch; the SIMD and AVX-512
//      kernels are reached only through the trait.
//   3. Maintain a fixed-size max-heap of the K smallest distances.
//   4. Return them sorted ascending by (distance, row_id).
//
// Tie-break convention: equal-distance hits are ordered by row_id
// ascending, comparing the u128 values numerically. This gives
// deterministic, reproducible results across runs. The Ord impl on
// HammingNNHit encodes this tie-break so both the heap eviction and
// the final sort respect it automatically. `ScalarKernel::hamming_top_k`
// breaks ties by candidate index instead, so the two top-K paths
// differ on equal distances.


mod hamming_nn_hit;
mod initial_heap_capacity;
mod ord_for_hamming_nn_hit;
mod partial_ord_for_hamming_nn_hit;
mod top_k;
pub use hamming_nn_hit::HammingNNHit;
pub(crate) use initial_heap_capacity::initial_heap_capacity;
pub use top_k::top_k;

#[cfg(test)]
mod tests;

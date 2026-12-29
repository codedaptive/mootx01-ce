// hamming_nn/hamming_nn_hit.rs: one hit from a top-K Hamming-NN scan.

/// One hit from a top-K Hamming-NN scan.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HammingNNHit {
    pub row_id: u128,         // 128-bit UUID
    pub distance: u32,
}

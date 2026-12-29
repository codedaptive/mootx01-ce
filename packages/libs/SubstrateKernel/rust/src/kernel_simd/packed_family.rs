// `PackedFamily`: the SoA layout of one HyperplaneFamily for SIMD SimHash.

use super::*;

/// SoA layout of one HyperplaneFamily for SIMD evaluation. The
/// 64 hyperplane positive/negative masks are stored as 16 groups
/// of 4 lanes each. Per-(group, word) access is a single u64x4
/// load instead of four scattered array indirections.
pub(super) struct PackedFamily {
    pub(super) positive: Vec<u64x4>,   // 16 groups × word_count entries
    pub(super) negative: Vec<u64x4>,
    pub(super) word_count: usize,
}

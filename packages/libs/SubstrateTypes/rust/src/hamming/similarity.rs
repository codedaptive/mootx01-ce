use crate::fingerprint256::Fingerprint256;

use super::{distance, ALL_BLOCKS};

/// Hamming similarity in [0.0, 1.0]. 1.0 = identical, 0.0 =
/// maximally distant. Defined as 1 - (distance / max). Returns 1.0 when
/// `blocks` selects no defined block (max is zero). Bits 4–7 are ignored.
pub fn similarity(a: &Fingerprint256, b: &Fingerprint256, blocks: u8) -> f64 {
    // Undefined selector bits must not inflate the maximum distance.
    let blocks = blocks & ALL_BLOCKS;
    let max = 64 * blocks.count_ones();
    if max == 0 { return 1.0; }
    1.0 - (distance(a, b, blocks) as f64) / (max as f64)
}

use crate::fingerprint256::Fingerprint256;
use crate::hyperplane::HyperplaneFamily;

use super::block;

/// Convenience: build a Fingerprint256 from four 64-bit
/// subhashes (one per block) and the four hyperplane families.
/// Each subhash is wrapped as a single-word input vector and
/// fed through the canonical `block` function. Used by ambient
/// feature extractors (cookbook § 3.9) which produce a per-
/// block subhash digest from the raw stream payload.
pub fn fingerprint_from_subhashes(
    subhashes: &[u64; 4],
    families: &[HyperplaneFamily; 4],
) -> Fingerprint256 {
    Fingerprint256::new(
        block(&[subhashes[0]], &families[0]),
        block(&[subhashes[1]], &families[1]),
        block(&[subhashes[2]], &families[2]),
        block(&[subhashes[3]], &families[3]),
    )
}

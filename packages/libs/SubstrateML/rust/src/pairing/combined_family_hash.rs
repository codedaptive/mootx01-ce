// pairing/combined_family_hash.rs
//
// `combined_family_hash`: Canonical hash over the 4-family set: FNV-1a-mix the per-family
// `canonical_hash()` outputs in block_index order.

use substrate_types::hyperplane::HyperplaneFamily;

/// Canonical hash over the 4-family set: FNV-1a-mix the per-family
/// `canonical_hash()` outputs in block_index order.
pub(super) fn combined_family_hash(families: &[HyperplaneFamily; 4]) -> u64 {
    let mut h: u64 = 0xCBF29CE484222325;
    for f in families {
        let part = f.canonical_hash();
        for b in part.to_be_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x100000001B3);
        }
    }
    h
}

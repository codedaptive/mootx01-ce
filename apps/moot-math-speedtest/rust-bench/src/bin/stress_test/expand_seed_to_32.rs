// HyperplaneFamily needs 32 seed bytes, while the bench RNG yields a u64.
// Four SplitMix64 rounds use the same increment and mixing constants as the
// substrate's SimHash PRNG; both ports encode the words little-endian to give
// the family generator the same seed bytes.
pub(crate) fn expand_seed_to_32(seed: u64) -> [u8; 32] {
    let mut out = [0u8; 32];
    let mut s = seed;
    for i in 0..4 {
        s = s.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = s;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^= z >> 31;
        out[i * 8..(i + 1) * 8].copy_from_slice(&z.to_le_bytes());
    }
    out
}

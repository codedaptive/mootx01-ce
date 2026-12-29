// SplitMix64 PRNG
//
// Deterministic, fast, well-mixed PRNG suitable for generating
// hyperplane bit patterns from a 32-byte seed. Not cryptographic;
// fine here because the planes are not treated as secret. They are
// a deterministic function of the caller's seed, the input bit length
// and the density passed to generate, and nothing in this file keeps
// that seed private. What matters is determinism and good statistical
// distribution.

pub(super) struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    pub(super) fn new(seed: &[u8; 32]) -> Self {
        // Each 8-byte word is read little-endian: byte 0 is the least significant.
        let mut s: u64 = 0;
        for (i, &byte) in seed.iter().take(8).enumerate() {
            s |= (byte as u64) << (i * 8);
        }
        for chunk in 1..4 {
            let mut w: u64 = 0;
            for i in 0..8 {
                w |= (seed[chunk * 8 + i] as u64) << (i * 8);
            }
            s ^= w.wrapping_add(0x9E3779B97F4A7C15);
        }
        Self { state: s }
    }

    pub(super) fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
}

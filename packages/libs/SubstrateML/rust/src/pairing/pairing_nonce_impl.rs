// pairing/pairing_nonce_impl.rs
//
// Inherent impl of `PairingNonce`.

use super::PairingNonce;

impl PairingNonce {
    pub fn new(bytes: [u8; 32]) -> Self {
        Self { bytes }
    }

    /// Derive the SplitMix64 seed for shared-family generation by
    /// mixing the nonce with the lower estate UUID. Both estates
    /// compute identically.
    pub fn seed_with(&self, estate_a: [u8; 16], estate_b: [u8; 16]) -> u64 {
        let lower = if estate_a <= estate_b { estate_a } else { estate_b };
        let mut h: u64 = 0xCBF29CE484222325;
        for b in &self.bytes {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001B3);
        }
        for b in &lower {
            h ^= *b as u64;
            h = h.wrapping_mul(0x100000001B3);
        }
        h
    }
}

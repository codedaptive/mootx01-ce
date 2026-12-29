use super::DrawerMapping;
use uuid::Uuid;

impl DrawerMapping {
    // MARK: - FNV-1a 128-bit lineage_id — conformance anchor

    /// Derive a deterministic `lineage_id` from a note's stable source key.
    /// FNV-1a is the fallback lineage algorithm; `moot_id` frontmatter takes
    /// priority when present, and unchanged content skips supersession entirely.
    ///
    /// Implements FNV-1a (128-bit) over the key's UTF-8 bytes. The 128-bit hash
    /// is packed big-endian into a `Uuid` (high 8 bytes then low 8 bytes). This
    /// is the cross-language conformance anchor: for any given
    /// `stable_source_key`, every port must produce the same UUID.
    ///
    /// FNV-1a 128-bit constants:
    ///   offset basis high = 0x6c62272e07bb0142
    ///   offset basis low  = 0x62b821756295c58d
    ///   prime high        = 0x0000000001000000
    ///   prime low         = 0x000000000000013B
    pub fn lineage_id(stable_source_key: &str) -> Uuid {
        let offset_high: u64 = 0x6c62272e07bb0142;
        let offset_low: u64 = 0x62b821756295c58d;
        let prime_high: u64 = 0x0000000001000000;
        let prime_low: u64 = 0x000000000000013B;

        let mut h_high = offset_high;
        let mut h_low = offset_low;

        for &byte in stable_source_key.as_bytes() {
            // FNV-1a: XOR the low byte before multiply.
            h_low ^= byte as u64;
            // 128-bit multiply h * prime (mod 2^128).
            // The full product is (h_high * prime_high * 2^128 + ...) mod 2^128.
            // Only terms that contribute to the low 128 bits survive:
            //   new_low  = (h_low * prime_low) mod 2^64  (the low 64 bits)
            //   new_high = floor((h_low * prime_low) / 2^64)   <- carry from low*low
            //            + (h_high * prime_low) mod 2^64       <- low needs h_high
            //            + (h_low * prime_high) mod 2^64       <- prime_high * h_low
            //   (h_high * prime_high is discarded — it overflows 2^128 and is
            //   mod-2^128 equivalent to 0 for our accumulation)
            //
            // The exact 128-bit product of two u64 values, computed via u128
            // arithmetic (no overflow in Rust).
            let low_full = (h_low as u128).wrapping_mul(prime_low as u128);
            let new_low = low_full as u64;             // low 64 bits
            let carry_from_low = (low_full >> 64) as u64; // high 64 bits of low*low

            let new_high = h_high
                .wrapping_mul(prime_low)
                .wrapping_add(h_low.wrapping_mul(prime_high))
                .wrapping_add(carry_from_low);

            h_high = new_high;
            h_low = new_low;
        }

        // Pack 128-bit hash into a UUID (big-endian high then low), writing each
        // u64 byte-by-byte from bit 56 down to bit 0.
        let high_bytes = h_high.to_be_bytes();
        let low_bytes = h_low.to_be_bytes();
        Uuid::from_bytes([
            high_bytes[0], high_bytes[1], high_bytes[2], high_bytes[3],
            high_bytes[4], high_bytes[5], high_bytes[6], high_bytes[7],
            low_bytes[0],  low_bytes[1],  low_bytes[2],  low_bytes[3],
            low_bytes[4],  low_bytes[5],  low_bytes[6],  low_bytes[7],
        ])
    }
}

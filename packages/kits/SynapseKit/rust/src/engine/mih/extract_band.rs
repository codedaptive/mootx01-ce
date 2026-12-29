//! `extract_band`: one band's substring of an Engram.

use super::*;

// ── Band extraction (§1.7) ───────────────────────────────────────────────────

/// Extract band `band_index` from a 256-bit Engram as a u64.
///
/// Canonical bit numbering (§0.1): bit i lives in word w[i/64] at
/// position i%64 (0 = LSB). The four words map to:
///   w[0] = block0 (bits 0-63)
///   w[1] = block1 (bits 64-127)
///   w[2] = block2 (bits 128-191)
///   w[3] = block3 (bits 192-255)
///
/// For m ∈ {4,8,16,32}: sub_bits ∈ {64,32,16,8}. Every band lies wholly
/// within one word — no word-straddle (the else-branch in §1.7 is dead).
///
/// Reference formula (§1.7):
///   start   = band_index * sub_bits
///   lo_word = start / 64
///   lo_off  = start % 64
///   mask    = if sub_bits==64 { u64::MAX } else { (1<<sub_bits)-1 }
///   return (w[lo_word] >> lo_off) & mask
pub(super) fn extract_band(engram: &Engram, band_index: u32, sub_bits: u32) -> u64 {
    let start   = band_index * sub_bits;
    let lo_word = (start / 64) as usize;
    let lo_off  = start % 64;

    let word: u64 = match lo_word {
        0 => engram.block0,
        1 => engram.block1,
        2 => engram.block2,
        3 => engram.block3,
        _ => 0,  // unreachable for m ∈ {4,8,16,32}
    };

    let mask: u64 = if sub_bits == 64 {
        u64::MAX
    } else {
        (1u64 << sub_bits) - 1
    };
    (word >> lo_off) & mask
}

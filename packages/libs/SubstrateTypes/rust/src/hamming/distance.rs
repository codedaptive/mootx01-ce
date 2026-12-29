use crate::fingerprint256::Fingerprint256;

use super::{ALL_BLOCKS, BLOCK_0, BLOCK_1, BLOCK_2, BLOCK_3};

/// Hamming distance between two 256-bit fingerprints. Default
/// uses all four blocks (full 256-bit distance). Restrict via the
/// `blocks` bitmask for per-aspect distance.
///
/// Returns an integer in [0, 64 * popcount(blocks & ALL_BLOCKS)]. For the
/// full fingerprint that's [0, 256]. Bits 4–7 are ignored.
///
/// Full-block calls (`blocks == ALL_BLOCKS`) take a single zip4 popcount
/// fast path; partial masks sum the selected blocks individually.
#[inline]
pub fn distance(a: &Fingerprint256, b: &Fingerprint256, blocks: u8) -> u32 {
    // Only the four fingerprint blocks contribute, including on the fast path.
    let blocks = blocks & ALL_BLOCKS;
    // Full-blocks fast path — the common case.
    if blocks == ALL_BLOCKS {
        return a.zip4(b, |x, y| x ^ y).popcount();
    }
    let mut d: u32 = 0;
    if blocks & BLOCK_0 != 0 { d += (a.block0 ^ b.block0).count_ones(); }
    if blocks & BLOCK_1 != 0 { d += (a.block1 ^ b.block1).count_ones(); }
    if blocks & BLOCK_2 != 0 { d += (a.block2 ^ b.block2).count_ones(); }
    if blocks & BLOCK_3 != 0 { d += (a.block3 ^ b.block3).count_ones(); }
    d
}

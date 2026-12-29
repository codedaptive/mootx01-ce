// bit_field/hamming_distance.rs: bit positions where two bitmaps differ.

use super::popcount;

/// Hamming distance between two bitmaps — the number of bit
/// positions where they differ. `hamming_distance(a, b) == popcount(a ^ b)`.
#[inline]
pub fn hamming_distance(a: i64, b: i64) -> i32 {
    popcount(a ^ b)
}

// basis_generation.rs: `basis_generation`, the basis-generation field reader.

use super::{INDEX_GENERATION_SHIFT};

/// The 4-bit basis-generation stamp from bits 12–15.
#[inline]
pub fn basis_generation(bitmap: i64) -> i64 {
    (bitmap >> INDEX_GENERATION_SHIFT) & 0xF
}

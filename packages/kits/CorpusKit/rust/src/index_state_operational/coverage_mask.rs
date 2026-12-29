// coverage_mask.rs: `coverage_mask`, the coverage-mask field reader.

use super::{INDEX_COVERAGE_MASK_SHIFT};

/// The 8-bit coverage mask from bits 4–11.
#[inline]
pub fn coverage_mask(bitmap: i64) -> i64 {
    (bitmap >> INDEX_COVERAGE_MASK_SHIFT) & 0xFF
}

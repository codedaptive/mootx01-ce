// clearing_coverage_and_generation.rs: `clearing_coverage_and_generation`, the coverage-and-generation clearer.

use super::{INDEX_COVERAGE_MASK, INDEX_GENERATION_MASK};

/// Return a new bitmap value with coverage mask and generation cleared.
#[inline]
pub fn clearing_coverage_and_generation(bitmap: i64) -> i64 {
    bitmap & !(INDEX_COVERAGE_MASK | INDEX_GENERATION_MASK)
}

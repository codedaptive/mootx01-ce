// is_fully_covered.rs: `is_fully_covered`, the full-coverage test under a config mask and generation.

use super::{basis_generation, coverage_mask};

/// True when coverage is complete under `config_mask` and generation matches.
#[inline]
pub fn is_fully_covered(bitmap: i64, config_mask: i64, current_generation: i64) -> bool {
    if basis_generation(bitmap) != current_generation {
        return false;
    }
    (coverage_mask(bitmap) & config_mask) == config_mask
}

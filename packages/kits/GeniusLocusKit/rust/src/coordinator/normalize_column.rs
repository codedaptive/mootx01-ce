//! `EstateCoordinator::normalize_column`: Min-max normalise a mutable Vec column to [0, 1] over its
//! first `count` elements; an all-zero column stays 0.0 and a non-zero uniform column becomes 0.5.

use super::*;

impl EstateCoordinator {
    /// Min-max normalise a mutable Vec column to [0, 1] over its first `count` elements
    /// (GENIUSLOCUSKIT_SPEC.md "empty-store exclusion"; Swift `normalizedCopy` is the twin).
    ///
    ///   - NaN → 0 before normalisation.
    ///   - All-zero column: slots remain 0.0 (absent signal contributes nothing).
    ///   - Non-zero uniform column (positive or negative): slots set to 0.5 (measured but
    ///     informationally flat).
    ///   - Varying column: standard min-max scale to [0, 1].
    pub(super) fn normalize_column(col: &mut Vec<f32>, count: usize) {
        if count == 0 { return; }
        for v in &mut col[..count] {
            if v.is_nan() { *v = 0.0; }
        }
        let mut lo = col[0];
        let mut hi = col[0];
        for &v in &col[1..count] {
            if v < lo { lo = v; }
            if v > hi { hi = v; }
        }
        let range = hi - lo;
        if range == 0.0 {
            // All-zero (lo == 0): no measurement, slots stay 0.0.
            if lo != 0.0 {
                for v in &mut col[..count] { *v = 0.5; }
            }
        } else {
            for v in &mut col[..count] {
                *v = (*v - lo) / range;
            }
        }
    }
}

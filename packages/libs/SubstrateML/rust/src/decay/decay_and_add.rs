// decay/decay_and_add.rs
//
// `decay_and_add`: Apply decay AND add new evidence atomically.

use super::{apply, DecayingMatrix};

/// Apply decay AND add new evidence atomically. Decay first (to
/// current time), then add. This is the canonical pattern for
/// online updates from the verb layer.
///
/// Forwards empty estate and ts=0 to `apply`; callers that want
/// VizGraph telemetry should call `apply` directly with their estate
/// and ts values, then add separately.
pub fn decay_and_add(matrix: &mut DecayingMatrix,
                     now_seconds: i64,
                     row: usize, col: usize,
                     increment: f64) {
    // Empty estate and ts=0: no-op emit (monitoring off by default).
    apply(matrix, now_seconds, "", 0.0);
    matrix.add(row, col, increment);
}

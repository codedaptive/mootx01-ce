// reduction_signals/squash.rs
//
// The `squash` function.

/// Monotonic squash of a non-negative raw score into `[0, 1)`: `x / (1 + x)`.
/// Negative inputs clamp to 0.
pub fn squash(x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    x / (1.0 + x)
}

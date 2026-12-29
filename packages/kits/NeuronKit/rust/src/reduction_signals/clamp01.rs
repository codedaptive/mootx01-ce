// reduction_signals/clamp01.rs
//
// The `clamp01` function.

/// Clamp a value into `[0, 1]`.
pub fn clamp01(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

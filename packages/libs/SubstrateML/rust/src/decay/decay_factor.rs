// decay/decay_factor.rs
//
// `decay_factor`: Compute the decay factor that would be applied for a given elapsed time and
// half-life.

/// Compute the decay factor that would be applied for a given
/// elapsed time and half-life. Useful for projecting "what will
/// this matrix look like in 30 days" without mutating.
pub fn decay_factor(elapsed_seconds: f64, half_life_seconds: f64) -> f64 {
    if elapsed_seconds <= 0.0 {
        return 1.0;
    }
    (-elapsed_seconds * std::f64::consts::LN_2 / half_life_seconds).exp()
}

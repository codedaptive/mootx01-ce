//! `sample_normal`: Draw a standard Normal(0, 1) sample using the Box-Muller transform.

use crate::random_walks::{RandomWalks, SplitMix64};

/// Draw a standard Normal(0, 1) sample using the Box-Muller transform.
///
/// Box-Muller: `z = sqrt(-2 · ln(u1)) · cos(2π · u2)`, with
/// `u1, u2 ~ Uniform[0, 1)`. Returns the cosine branch (a single sample
/// per call); the sine branch is intentionally discarded so RNG
/// consumption is a fixed two uniforms per call and the stream
/// stays aligned (no hidden cached-sample state).
///
/// `u1` is clamped up to `f64::MIN_POSITIVE` so `ln` is defined when the
/// RNG yields exactly zero. The clamp is numerically invisible in practice
/// and applied identically everywhere.
#[inline]
pub fn sample_normal(rng: &mut SplitMix64) -> f64 {
    let u1 = RandomWalks::uniform01(rng).max(f64::MIN_POSITIVE);
    let u2 = RandomWalks::uniform01(rng);
    (-2.0 * u1.ln()).sqrt() * (2.0 * std::f64::consts::PI * u2).cos()
}

//! `sample_gamma`: Draw a sample from Gamma(shape, scale = 1) using Marsaglia-Tsang (2000).

use crate::random_walks::{RandomWalks, SplitMix64};

use super::sample_normal;

/// Draw a sample from Gamma(shape, scale = 1) using Marsaglia-Tsang (2000).
///
/// For `shape >= 1` the Marsaglia-Tsang squeeze-and-log rejection method
/// is used: `d = shape - 1/3`, `c = 1/sqrt(9d)`; propose `x ~ N(0,1)`,
/// `v = (1 + c·x)^3` (requiring `v > 0`), accept on the squeeze test
/// `u < 1 - 0.0331·x^4` or the log test
/// `ln(u) < 0.5·x^2 + d·(1 - v + ln(v))`. Expected iterations are O(1) —
/// the squeeze test accepts most proposals without a log.
///
/// For `shape < 1` the Ahrens-Dieter reduction is applied:
/// `Gamma(α) = Gamma(α+1) · U^(1/α)`, so the main branch only ever handles
/// `shape >= 1`. The reduction draws one extra uniform before the
/// recursive Gamma(α+1) draw; the order is fixed so the streams stay aligned.
///
/// # Panics
/// Panics if `shape <= 0` — undefined for the Gamma distribution and a
/// caller error.
pub fn sample_gamma(shape: f64, rng: &mut SplitMix64) -> f64 {
    assert!(shape > 0.0, "Gamma shape must be positive (got {shape})");
    if shape < 1.0 {
        // Ahrens-Dieter reduction so the main branch only handles
        // shape >= 1. The uniform is drawn BEFORE the recursive
        // Gamma(shape+1) draw; the order is pinned by conformance.
        let u = RandomWalks::uniform01(rng);
        let base = sample_gamma(shape + 1.0, rng);
        return base * u.powf(1.0 / shape);
    }
    // Marsaglia-Tsang (2000): d = shape - 1/3, c = 1/sqrt(9d).
    let d = shape - 1.0 / 3.0;
    let c = 1.0 / (9.0 * d).sqrt();
    loop {
        // Rejection loop: x ~ N(0,1), v = (1 + cx)^3, require v > 0.
        let (x, v) = loop {
            let x = sample_normal(rng);
            let v = 1.0 + c * x;
            if v > 0.0 {
                break (x, v);
            }
        };
        let v = v * v * v; // cube
        let u = RandomWalks::uniform01(rng);
        let x_sq = x * x;
        // Squeeze test — avoids the log for the overwhelming majority of
        // proposals (Marsaglia-Tsang's constant 0.0331).
        if u < 1.0 - 0.0331 * (x_sq * x_sq) {
            return d * v;
        }
        // Log acceptance test (exact boundary).
        if u.ln() < 0.5 * x_sq + d * (1.0 - v + v.ln()) {
            return d * v;
        }
        // Reject: loop back (rare path — expected constant iterations).
    }
}

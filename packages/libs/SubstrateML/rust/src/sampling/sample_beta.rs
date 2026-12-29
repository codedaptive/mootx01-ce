//! `sample_beta`: Draw a sample from Beta(alpha, beta) using two Gamma samples.

use crate::random_walks::SplitMix64;

use super::sample_gamma;

/// Draw a sample from Beta(alpha, beta) using two Gamma samples.
///
/// `Beta(α, β) = Gamma(α, 1) / (Gamma(α, 1) + Gamma(β, 1))`. The two Gamma
/// draws share the threaded RNG, so the α draw consumes its words first,
/// then the β draw.
///
/// Returns 0.5 when both Gamma draws are zero (a degenerate sum that
/// cannot occur for `alpha, beta >= 1`, but is handled so the function is
/// total). For `alpha, beta > 0` the result lies in `[0, 1]`.
///
/// # Panics
/// Panics if `alpha <= 0` or `beta <= 0`.
pub fn sample_beta(alpha: f64, beta: f64, rng: &mut SplitMix64) -> f64 {
    assert!(alpha > 0.0, "Beta alpha must be positive (got {alpha})");
    assert!(beta > 0.0, "Beta beta must be positive (got {beta})");
    let g1 = sample_gamma(alpha, rng);
    let g2 = sample_gamma(beta, rng);
    let total = g1 + g2;
    if total <= 0.0 {
        return 0.5;
    }
    g1 / total
}

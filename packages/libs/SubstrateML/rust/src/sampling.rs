//! Sampling — deterministic continuous-distribution sampling primitives
//! for the substrate, cookbook §8.17.
//!
//! These three primitives are the sampling math underneath the
//! Thompson-Sampling bandit used by NeuronKit's dreaming-trigger selector
//! (NEURONKIT_SPEC §3.4). The bandit *policy* (arms, observe, argmax over
//! `DreamingTriggerMode`) stays in NeuronKit; the *sampling math* is a
//! substrate atomic so one implementation serves every consumer (I-25:
//! one implementation per substrate atomic, kits never reimplement).
//!
//!   `sample_normal(rng)`          — Normal(0, 1) via Box-Muller
//!   `sample_gamma(shape, rng)`    — Gamma(shape, scale=1) via Marsaglia-Tsang
//!   `sample_beta(alpha, beta, rng)` — Beta(α, β) via the Gamma ratio
//!
//! All randomness routes through the `SplitMix64` instance supplied by
//! the caller (the substrate PRNG owned by `random_walks`). Uniform draws
//! use `RandomWalks::uniform01`, whose 53-high-bits construction is
//! identical across implementations, so the whole sampling stream is
//! reproducible from a single seed.
//!
//! CONFORMANCE: the scalar reference is the conformance oracle. Outputs
//! are exact IEEE-754 f64 values; bit-identity across implementations is a hard
//! requirement, gated by the `sampling` conformance vector
//! (docs/validation/substrate_math_performance/test-harness/vectors/sampling.json)
//! over the canonical seed. The algorithms use transcendentals (ln, sqrt, cos,
//! powf); the substrate already commits to platform-libm transcendentals being
//! bit-identical across implementations on the target hardware — see FFT (§8.10).
//! The FFT output is pinned by the `fft` CRC gate (0xeae5c063,
//! docs/engineering/HARNESS_REFERENCE.md); that gate is harness-side, and this
//! crate's tests do not check it.
//!
//! DETERMINISM: a call consumes a data-dependent number of RNG words
//! (Gamma's rejection loop and the shape<1 reduction draw variable
//! counts), but for a fixed (inputs, seed, starting RNG state) the word
//! sequence — and therefore every sample — is reproducible. The RNG is
//! threaded by `&mut`, never copied, so the consumer observes the
//! post-sample state and can chain draws deterministically (this is how
//! the bandit draws one Beta per arm from a single seeded stream).
//!
//! Cookbook references:
//!   §8.17  Sampling primitives (this module and sampling/; live contract SUBSTRATEML_SPEC § 5.5a)
//!   §8.12  Bradley-Terry (adjacent learning math; the bandit's sibling)
//!   §7.4   RandomWalks (owner of SplitMix64 + uniform01, reused here)
//!
//! This root is over 150 lines only because of its inline tests.

mod sample_beta;
mod sample_gamma;
mod sample_normal;

pub use sample_beta::sample_beta;
pub use sample_gamma::sample_gamma;
pub use sample_normal::sample_normal;

#[cfg(test)]
use crate::random_walks::{RandomWalks, SplitMix64};

// MARK: - Properties
//
//   deterministic:    same (inputs, seed, starting RNG state) → same
//                     sample sequence, in both reference language ports.
//   normal-fixed-rng: sample_normal consumes exactly two uniforms per
//                     call (cosine branch only; no cached sine sample).
//   gamma-support:    sample_gamma(shape>0) returns a value in [0, ∞).
//   beta-support:     sample_beta(α>0, β>0) returns a value in [0, 1].
//   rng-threaded:     the RNG is &mut, never copied — consumers chain
//                     draws (one Beta per bandit arm) off one stream.

#[cfg(test)]
mod tests {
    use super::*;

    // The canonical conformance seed (matches the sampling.json vector
    // generator). Kept in sync with the harness.
    const SEED: u64 = 0xCAFE_BABE_DEAD_BEEF;

    #[test]
    fn normal_consumes_two_uniforms() {
        // sample_normal must advance the RNG exactly as two uniform01
        // draws would — proves the fixed-consumption property.
        let mut a = SplitMix64::new(SEED);
        let _ = sample_normal(&mut a);

        let mut b = SplitMix64::new(SEED);
        let _ = RandomWalks::uniform01(&mut b);
        let _ = RandomWalks::uniform01(&mut b);

        assert_eq!(a.state, b.state, "sample_normal must consume exactly two uniforms");
    }

    #[test]
    fn normal_is_deterministic() {
        let mut a = SplitMix64::new(SEED);
        let mut b = SplitMix64::new(SEED);
        for _ in 0..1000 {
            assert_eq!(sample_normal(&mut a).to_bits(), sample_normal(&mut b).to_bits());
        }
    }

    #[test]
    fn normal_mean_near_zero() {
        let mut rng = SplitMix64::new(SEED);
        let n = 100_000;
        let mut sum = 0.0;
        for _ in 0..n {
            sum += sample_normal(&mut rng);
        }
        let mean = sum / (n as f64);
        // Standard error ~ 1/sqrt(n) ≈ 0.003; 0.05 is a generous band.
        assert!(mean.abs() < 0.05, "Normal sample mean drifted: {mean}");
    }

    #[test]
    fn gamma_is_deterministic() {
        for &shape in &[0.3_f64, 0.5, 1.0, 2.0, 5.5, 50.0] {
            let mut a = SplitMix64::new(SEED);
            let mut b = SplitMix64::new(SEED);
            for _ in 0..200 {
                assert_eq!(
                    sample_gamma(shape, &mut a).to_bits(),
                    sample_gamma(shape, &mut b).to_bits(),
                    "Gamma not deterministic at shape {shape}"
                );
            }
        }
    }

    #[test]
    fn gamma_is_nonnegative() {
        let mut rng = SplitMix64::new(SEED);
        for &shape in &[0.1_f64, 0.5, 1.0, 3.0, 20.0] {
            for _ in 0..1000 {
                let g = sample_gamma(shape, &mut rng);
                assert!(g >= 0.0, "Gamma({shape}) produced negative {g}");
                assert!(g.is_finite(), "Gamma({shape}) produced non-finite {g}");
            }
        }
    }

    #[test]
    fn gamma_mean_near_shape() {
        // E[Gamma(shape, 1)] = shape.
        for &shape in &[0.5_f64, 1.0, 2.0, 5.0] {
            let mut rng = SplitMix64::new(SEED ^ shape.to_bits());
            let n = 50_000;
            let mut sum = 0.0;
            for _ in 0..n {
                sum += sample_gamma(shape, &mut rng);
            }
            let mean = sum / (n as f64);
            // Gamma variance = shape; SE = sqrt(shape/n). 5% relative band.
            assert!(
                (mean - shape).abs() < 0.05 * shape + 0.02,
                "Gamma({shape}) mean {mean} far from {shape}"
            );
        }
    }

    #[test]
    fn beta_is_deterministic() {
        let mut a = SplitMix64::new(SEED);
        let mut b = SplitMix64::new(SEED);
        for _ in 0..500 {
            assert_eq!(
                sample_beta(2.0, 3.0, &mut a).to_bits(),
                sample_beta(2.0, 3.0, &mut b).to_bits()
            );
        }
    }

    #[test]
    fn beta_in_unit_interval() {
        let mut rng = SplitMix64::new(SEED);
        for &(a, b) in &[(1.0_f64, 1.0_f64), (2.0, 5.0), (0.5, 0.5), (10.0, 1.0)] {
            for _ in 0..1000 {
                let x = sample_beta(a, b, &mut rng);
                assert!((0.0..=1.0).contains(&x), "Beta({a},{b}) out of [0,1]: {x}");
            }
        }
    }

    #[test]
    fn beta_mean_near_analytic() {
        // E[Beta(α, β)] = α / (α + β).
        for &(a, b) in &[(2.0_f64, 3.0_f64), (1.0, 1.0), (5.0, 2.0)] {
            let mut rng = SplitMix64::new(SEED ^ ((a as u64) << 8 | (b as u64)));
            let n = 50_000;
            let mut sum = 0.0;
            for _ in 0..n {
                sum += sample_beta(a, b, &mut rng);
            }
            let mean = sum / (n as f64);
            let expected = a / (a + b);
            assert!(
                (mean - expected).abs() < 0.02,
                "Beta({a},{b}) mean {mean} far from {expected}"
            );
        }
    }

    #[test]
    #[should_panic(expected = "Gamma shape must be positive")]
    fn gamma_rejects_nonpositive_shape() {
        let mut rng = SplitMix64::new(SEED);
        let _ = sample_gamma(0.0, &mut rng);
    }

    #[test]
    #[should_panic(expected = "Beta alpha must be positive")]
    fn beta_rejects_nonpositive_alpha() {
        let mut rng = SplitMix64::new(SEED);
        let _ = sample_beta(0.0, 1.0, &mut rng);
    }
}

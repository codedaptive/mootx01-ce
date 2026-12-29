// Sampling.swift
//
// Deterministic continuous-distribution sampling primitives for the
// substrate, cookbook §8.17.
//
// These three primitives are the sampling math underneath the
// Thompson-Sampling bandit used by NeuronKit's dreaming-trigger
// selector (NEURONKIT_SPEC §3.4). The bandit *policy* (arms,
// observe, argmax over DreamingTriggerMode) stays in NeuronKit; the
// *sampling math* is a substrate atomic so that one implementation
// serves every consumer (I-25: one implementation per substrate
// atomic, kits never reimplement).
//
//   sampleNormal(rng:)            — Normal(0, 1) via Box-Muller
//   sampleGamma(shape:rng:)       — Gamma(shape, scale=1) via Marsaglia-Tsang
//   sampleBeta(alpha:beta:rng:)   — Beta(α, β) via the Gamma ratio
//
// All randomness routes through the SplitMix64 instance supplied by
// the caller (the substrate PRNG owned by RandomWalks). Uniform draws
// use RandomWalks.uniform01, whose 53-high-bits construction is
// fixed, so the entire sampling stream is reproducible from a single seed.
//
// CONFORMANCE: the scalar reference is the conformance oracle. The
// outputs are exact IEEE-754 f64 values; bit-identity is a hard requirement, gated by the `sampling` conformance vector
// (docs/validation/substrate_math_performance/test-harness/vectors/sampling.json) over the canonical seed. The
// algorithms use transcendentals (log, sqrt, cos, pow); the substrate
// already commits to platform-libm transcendentals being bit-identical
// on the target hardware. The FFT output is pinned by the `fft` CRC gate
// (0xeae5c063, docs/engineering/HARNESS_REFERENCE.md). That gate is
// harness-side; the zone's tests do not check it.
//
// DETERMINISM: a call consumes a data-dependent number of RNG words
// (Gamma's rejection loop and the shape<1 reduction draw variable
// counts), but for a fixed (inputs, seed, starting RNG state) the word
// sequence — and therefore every sample — is reproducible. The RNG is
// threaded by `inout`, never copied, so the consumer observes the
// post-sample state and can chain draws deterministically (this is how
// the bandit draws one Beta per arm from a single seeded stream).
//
// Cookbook references:
//   §8.17  Sampling primitives (this file and its Sampling+ extensions)
//   §8.12  Bradley-Terry (adjacent learning math; the bandit's sibling)
//   §7.4   RandomWalks (owner of SplitMix64 + uniform01, reused here)

import Foundation
import SubstrateTypes

/// Deterministic continuous-distribution sampling primitives.
///
/// Stateless namespace: every entry point takes an `inout SplitMix64`
/// so the caller owns and threads the RNG state. No global RNG, no
/// `Date()`, no non-deterministic source — same seed, same starting
/// state ⇒ same sample sequence in both language ports.
public enum Sampling {

    /// Draw a standard Normal(0, 1) sample using the Box-Muller transform.
    ///
    /// Box-Muller: `z = sqrt(-2 · ln(u1)) · cos(2π · u2)`, with
    /// `u1, u2 ~ Uniform[0, 1)`. Returns the cosine branch (a single
    /// sample per call); the sine branch is intentionally discarded so
    /// the RNG consumption is a fixed two uniforms per call and the
    /// stream stays aligned (no hidden cached-sample state).
    ///
    /// `u1` is clamped up to `Double.leastNormalMagnitude` so `ln` is
    /// defined when the RNG yields exactly zero. The clamp is
    /// numerically invisible in practice (P[u1 == 0] ≈ 2⁻⁵³ from the
    /// uniform construction; the clamp value is far smaller still).
    ///
    /// - Parameter rng: the caller's SplitMix64 state, threaded by reference.
    /// - Returns: one sample from Normal(0, 1).
    @inlinable
    public static func sampleNormal(rng: inout SplitMix64) -> Double {
        let u1 = max(RandomWalks.uniform01(&rng), Double.leastNormalMagnitude)
        let u2 = RandomWalks.uniform01(&rng)
        return (-2.0 * log(u1)).squareRoot() * cos(2.0 * Double.pi * u2)
    }
}

// MARK: - Properties
//
//   deterministic:   same (inputs, seed, starting RNG state) → same
//                    sample sequence, in both reference language ports.
//   normal-fixed-rng: sampleNormal consumes exactly two uniforms per
//                     call (cosine branch only; no cached sine sample).
//   gamma-support:   sampleGamma(shape>0) returns a value in [0, ∞).
//   beta-support:    sampleBeta(α>0, β>0) returns a value in [0, 1].
//   rng-threaded:    the RNG is inout, never copied — consumers chain
//                    draws (one Beta per bandit arm) off one stream.
//
// MARK: - Cookbook references
//   §8.17 (sampling), §8.12 (Bradley-Terry), §7.4 (RandomWalks)

// Sampling+Beta.swift
//
// The Beta sampler of `Sampling` (Sampling.swift).

import Foundation
import SubstrateTypes

extension Sampling {
    /// Draw a sample from Beta(alpha, beta) using two Gamma samples.
    ///
    /// `Beta(α, β) = Gamma(α, 1) / (Gamma(α, 1) + Gamma(β, 1))`. The two
    /// Gamma draws share the threaded RNG, so the α draw consumes its
    /// words first, then the β draw.
    ///
    /// Returns 0.5 when both Gamma draws are zero (a degenerate sum that
    /// cannot occur for `alpha, beta >= 1`, but is handled so the
    /// function is total). For `alpha, beta > 0` the result lies in
    /// `[0, 1]`.
    ///
    /// - Precondition: `alpha > 0` and `beta > 0`.
    /// - Parameters:
    ///   - alpha: the first Beta shape parameter (α), must be > 0.
    ///   - beta: the second Beta shape parameter (β), must be > 0.
    ///   - rng: the caller's SplitMix64 state, threaded by reference.
    /// - Returns: one sample from Beta(α, β).
    public static func sampleBeta(alpha: Double, beta: Double, rng: inout SplitMix64) -> Double {
        precondition(alpha > 0.0, "Beta alpha must be positive (got \(alpha))")
        precondition(beta > 0.0, "Beta beta must be positive (got \(beta))")
        let g1 = sampleGamma(shape: alpha, rng: &rng)
        let g2 = sampleGamma(shape: beta, rng: &rng)
        let total = g1 + g2
        guard total > 0.0 else { return 0.5 }
        return g1 / total
    }
}

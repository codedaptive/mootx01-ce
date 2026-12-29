// Sampling+Gamma.swift
//
// The Gamma sampler of `Sampling` (Sampling.swift).

import Foundation
import SubstrateTypes

extension Sampling {
    /// Draw a sample from Gamma(shape, scale = 1) using Marsaglia-Tsang (2000).
    ///
    /// For `shape >= 1` the Marsaglia-Tsang squeeze-and-log rejection
    /// method is used: `d = shape - 1/3`, `c = 1/sqrt(9d)`; propose
    /// `x ~ N(0,1)`, `v = (1 + c·x)³` (requiring `v > 0`), accept on the
    /// squeeze test `u < 1 - 0.0331·x⁴` or the log test
    /// `ln(u) < 0.5·x² + d·(1 - v + ln(v))`. Expected iterations are
    /// O(1) — the squeeze test accepts most proposals without a log.
    ///
    /// For `shape < 1` the Ahrens-Dieter reduction is applied:
    /// `Gamma(α) = Gamma(α+1) · U^(1/α)`, so the main branch only ever
    /// handles `shape >= 1`. The reduction draws one extra uniform
    /// before the recursive Gamma(α+1) draw; the draw order is fixed.
    ///
    /// - Precondition: `shape > 0`. Shape ≤ 0 is undefined for the Gamma
    ///   distribution and indicates a caller error.
    /// - Parameters:
    ///   - shape: the Gamma shape parameter (k / α), must be > 0.
    ///   - rng: the caller's SplitMix64 state, threaded by reference.
    /// - Returns: one sample from Gamma(shape, 1).
    public static func sampleGamma(shape: Double, rng: inout SplitMix64) -> Double {
        precondition(shape > 0.0, "Gamma shape must be positive (got \(shape))")
        if shape < 1.0 {
            // Ahrens-Dieter reduction so the main branch only handles
            // shape >= 1. The uniform is drawn BEFORE the recursive
            // Gamma(shape+1) draw; the order is part of the stream contract.
            let u = RandomWalks.uniform01(&rng)
            let base = sampleGamma(shape: shape + 1.0, rng: &rng)
            return base * pow(u, 1.0 / shape)
        }
        // Marsaglia-Tsang (2000): d = shape - 1/3, c = 1/sqrt(9d).
        let d = shape - 1.0 / 3.0
        let c = 1.0 / (9.0 * d).squareRoot()
        while true {
            var x: Double
            var v: Double
            // Rejection loop: x ~ N(0,1), v = (1 + cx)^3, require v > 0.
            repeat {
                x = sampleNormal(rng: &rng)
                v = 1.0 + c * x
            } while v <= 0.0
            v = v * v * v  // cube
            let u = RandomWalks.uniform01(&rng)
            let xSq = x * x
            // Squeeze test — avoids the log for the overwhelming majority
            // of proposals (Marsaglia-Tsang's constant 0.0331).
            if u < 1.0 - 0.0331 * (xSq * xSq) {
                return d * v
            }
            // Log acceptance test (exact boundary).
            if log(u) < 0.5 * xSq + d * (1.0 - v + log(v)) {
                return d * v
            }
            // Reject: loop back (rare path — expected constant iterations).
        }
    }
}

// NMFDoubleFrobeniusSquaredRNG.swift
//
// Part of the experimental f64/Frobenius² NMF; the overview is in NMFDoubleFrobeniusSquared.swift.

import Foundation

// MARK: - Deterministic RNG

/// SplitMix64 seeded PRNG for `NMFDoubleFrobeniusSquared`.
///
/// This is the initialization RNG of this variant: the 53
/// high bits of each SplitMix64 output are divided by 2^53, then floored
/// to 1e-3 so no initial cell is exactly zero (multiplicative updates
/// cannot recover from a zero cell). This is algorithmically different
/// from the substrate canonical `SplitMix64` used by
/// `NMFAlternatingLeastSquares` (which uses 16 low bits and no floor).
///
/// The PRNG constants are identical to SubstrateML's `RandomWalks.SplitMix64`
/// — only the output transformation differs. Bit-identity is enforced by the
/// conformance harness.
struct NMFDoubleFrobeniusSquaredRNG {
    var state: UInt64

    /// Advance the PRNG and return the next u64.
    mutating func next() -> UInt64 {
        state &+= 0x9E3779B97F4A7C15
        var z = state
        z = (z ^ (z >> 30)) &* 0xBF58476D1CE4E5B9
        z = (z ^ (z >> 27)) &* 0x94D049BB133111EB
        return z ^ (z >> 31)
    }

    /// Next non-negative double in `[1e-3, 1)`. Uses top 53 bits of the
    /// SplitMix64 output, scaled to [0, 1), then floored to 1e-3.
    /// The floor prevents exact-zero initial cells from sticking at zero
    /// under the multiplicative update.
    mutating func nextUnitNonNeg() -> Double {
        let bits = next() >> 11                        // top 53 bits
        let raw = Double(bits) / Double(1 << 53)
        return max(raw, 1e-3)
    }
}

// TemporalCausalityKey.swift
//
// Part of the T-matrix temporal causality fold; the overview is in TemporalCausalityFold.swift.

import Foundation
import SubstrateTypes

/// A directional lag-bucketed key for the T matrix, as produced by
/// TemporalCausalityFold.
///
/// Maps to `MatrixTemporalKey` in GeniusLocusKit; the caller converts
/// at the GeniusLocusKit boundary before writing to MatrixTier.
public struct TemporalCausalityKey: Hashable, Sendable, Codable {
    /// Earlier field-value coordinate (source in the causal pair).
    public let source: TemporalFieldCoord
    /// Later field-value coordinate (target in the causal pair).
    public let target: TemporalFieldCoord
    /// Log-spaced lag bucket in minutes: one of {1, 2, 4, 8, 16, 32, 64, 128}.
    public let lagBucket: Int

    public init(source: TemporalFieldCoord,
                target: TemporalFieldCoord,
                lagBucket: Int) {
        self.source = source
        self.target = target
        self.lagBucket = lagBucket
    }
}

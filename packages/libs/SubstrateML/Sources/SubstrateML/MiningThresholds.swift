// MiningThresholds.swift
//
// Part of pairwise association-rule mining; the overview is in AssociationRuleMining.swift.

import SubstrateTypes

/// Minimum-metric gates a candidate rule must clear to be emitted.
/// A rule passes when `support >= minSupport` AND
/// `confidence >= minConfidence`.
public struct MiningThresholds: Equatable, Sendable, Codable {
    public let minSupport: Double
    public let minConfidence: Double

    public init(minSupport: Double, minConfidence: Double) {
        self.minSupport = minSupport
        self.minConfidence = minConfidence
    }
}

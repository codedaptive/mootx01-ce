// AprioriThresholds.swift
//
// Part of the Apriori association-rule engine; the overview is in AprioriMining.swift.

import SubstrateTypes

// MARK: - Public types

/// Minimum-metric gates for the Apriori engine.
///
/// `maxK` bounds the total itemset size (antecedent + consequent).
/// At `maxK = 2` the engine emits only pairwise rules (equivalent to
/// `mineAssociationRules`). Default is 3.
public struct AprioriThresholds: Equatable, Sendable, Codable {
    /// Minimum fraction of rows that must contain the full itemset.
    public let minSupport: Double
    /// Minimum conditional probability P(consequent | antecedent).
    public let minConfidence: Double
    /// Minimum lift. Values below 1.0 admit anti-correlated rules; the
    /// default of 1.0 excludes them. Raising it limits output to strongly
    /// co-occurring patterns.
    public let minLift: Double
    /// Maximum total itemset size (antecedent items + 1 consequent).
    /// Capped below at 2; values < 2 are promoted to 2 so at least
    /// pairwise rules can be emitted.
    public let maxK: Int

    public init(
        minSupport: Double,
        minConfidence: Double,
        minLift: Double = 1.0,
        maxK: Int = 3
    ) {
        self.minSupport = minSupport
        self.minConfidence = minConfidence
        self.minLift = minLift
        self.maxK = max(2, maxK)
    }

    // Custom Decodable to prevent the Swift-synthesised init(from:) from
    // bypassing the maxK >= 2 floor. The synthesised path sets stored
    // properties directly from the encoded values without going through
    // the public init, so a payload carrying maxK = 0 or 1 would
    // produce an AprioriThresholds whose maxK is below the enforced minimum,
    // and the loop `for _ in 2...thresholds.maxK` would then trap at range construction.
    // This custom init routes through the public init so the clamping
    // (max(2, maxK)) is always applied regardless of the serialised value.
    public init(from decoder: Decoder) throws {
        let c = try decoder.container(keyedBy: CodingKeys.self)
        let decodedMinSupport    = try c.decode(Double.self, forKey: .minSupport)
        let decodedMinConfidence = try c.decode(Double.self, forKey: .minConfidence)
        let decodedMinLift       = try c.decode(Double.self, forKey: .minLift)
        let decodedMaxK          = try c.decode(Int.self,    forKey: .maxK)
        self.init(
            minSupport:    decodedMinSupport,
            minConfidence: decodedMinConfidence,
            minLift:       decodedMinLift,
            maxK:          decodedMaxK
        )
    }

    private enum CodingKeys: String, CodingKey {
        case minSupport, minConfidence, minLift, maxK
    }
}

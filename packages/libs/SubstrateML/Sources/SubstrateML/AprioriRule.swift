// AprioriRule.swift
//
// Part of the Apriori association-rule engine; the overview is in AprioriMining.swift.

import SubstrateTypes

/// One mined rule `antecedent → consequent` with five standard
/// metrics and a raw evidence count.
///
/// `antecedent` is sorted ascending on `Item.packed` so that equality
/// and serialisation are deterministic.
///
/// `conviction` is `+inf` when `confidence == 1`.
public struct AprioriRule: Equatable, Sendable, Codable {
    public let antecedent: [Item]
    public let consequent: Item
    public let support: Double
    public let confidence: Double
    public let lift: Double
    public let conviction: Double
    public let leverage: Double
    /// Raw row count: rows containing the full antecedent ∪ consequent.
    /// Used as the third sort key and as an interpretability handle for
    /// callers that want to inspect raw evidence.
    public let evidenceCount: Int

    public init(
        antecedent: [Item],
        consequent: Item,
        support: Double,
        confidence: Double,
        lift: Double,
        conviction: Double,
        leverage: Double,
        evidenceCount: Int
    ) {
        self.antecedent = antecedent
        self.consequent = consequent
        self.support = support
        self.confidence = confidence
        self.lift = lift
        self.conviction = conviction
        self.leverage = leverage
        self.evidenceCount = evidenceCount
    }
}

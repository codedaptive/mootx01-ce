// AssociationRule.swift
//
// Part of pairwise association-rule mining; the overview is in AssociationRuleMining.swift.

import SubstrateTypes

/// One mined pairwise rule `antecedent → consequent` with the five
/// standard metrics. `conviction` is `+inf` when confidence == 1
/// (the consequent always follows the antecedent in the data).
public struct AssociationRule: Equatable, Sendable, Codable {
    public let antecedent: Item
    public let consequent: Item
    public let support: Double
    public let confidence: Double
    public let lift: Double
    public let conviction: Double
    public let leverage: Double

    public init(
        antecedent: Item,
        consequent: Item,
        support: Double,
        confidence: Double,
        lift: Double,
        conviction: Double,
        leverage: Double
    ) {
        self.antecedent = antecedent
        self.consequent = consequent
        self.support = support
        self.confidence = confidence
        self.lift = lift
        self.conviction = conviction
        self.leverage = leverage
    }
}

import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

// MARK: - Result type

/// One relabeled mined pairwise rule, with the five standard metrics.
/// The antecedent and consequent are the original string labels
/// (e.g. "room:study", "kind:prose") rather than the packed Item indices.
public struct AssociationRuleResult: Sendable, Equatable {
    /// The antecedent label string (e.g. "room:study").
    public let antecedent: String
    /// The consequent label string (e.g. "kind:prose").
    public let consequent: String
    public let support: Double
    public let confidence: Double
    public let lift: Double
    public let conviction: Double
    public let leverage: Double
    /// Drawer ids of up to `associationExemplarCap` memories that satisfy
    /// BOTH sides of the rule, in the recall frame's deterministic order.
    /// These are follow-up addresses for hydrating evidence, not the full
    /// support set (`support × drawerCount` memories, which belongs to
    /// analysis). Empty for dataset-mode rules, whose rows are not drawers.
    public let exemplarDrawerIDs: [String]

    public init(
        antecedent: String, consequent: String,
        support: Double, confidence: Double,
        lift: Double, conviction: Double, leverage: Double,
        exemplarDrawerIDs: [String] = []
    ) {
        self.antecedent = antecedent
        self.consequent = consequent
        self.support = support
        self.confidence = confidence
        self.lift = lift
        self.conviction = conviction
        self.leverage = leverage
        self.exemplarDrawerIDs = exemplarDrawerIDs
    }
}

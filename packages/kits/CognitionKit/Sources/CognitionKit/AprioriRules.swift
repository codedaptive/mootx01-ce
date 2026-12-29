import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import SubstrateTypes

// MARK: - Apriori recipe

/// Multi-antecedent association-rule mining over the estate's audit log.
///
/// Delegates entirely to `GeniusLocusKit.mineAprioriRules(estate:thresholds:)`.
/// No label projection is needed: the engine works on raw `(field, value)` items
/// derived from the `RowAttributeView` of the audit log.
///
/// The output keeps the engine's `AprioriRule` values unchanged, so callers can
/// read all five metrics and the full multi-item antecedent list.
public struct AprioriRules: Recipe {

    public struct Input: Sendable {
        /// Apriori threshold gates: minSupport, minConfidence, minLift, maxK.
        public let thresholds: AprioriThresholds

        public init(thresholds: AprioriThresholds) {
            self.thresholds = thresholds
        }
    }

    public struct Output: Sendable {
        /// Mined rules sorted by lift DESC, confidence DESC, evidenceCount DESC.
        public let rules: [AprioriRule]

        public init(rules: [AprioriRule]) {
            self.rules = rules
        }
    }

    public init() {}

    public let name = "apriori_rules"
    public let version = "1.0.0"
    public let description =
        "Read the estate's audit log and mine multi-antecedent association rules via the Apriori algorithm."

    /// Requires the `associationRuleMining` capability gate (spec I-3).
    public let requiredCapabilities: [NeuronKitCapability] = [.associationRuleMining]

    /// Gate capabilities and mine association rules from the estate.
    public func run(
        input: Input,
        estate: EstateHandle,
        kit: GeniusLocusKit
    ) async throws -> Output {
        try await run(input: input, estate: estate, reads: kit)
    }

    /// Gate capabilities and mine association rules through the supplied reads.
    func run(
        input: Input,
        estate: EstateHandle,
        reads: some RecipeEstateReads
    ) async throws -> Output {
        // B-5: verify capabilities before any substrate touch.
        try verifyCapabilities(required: requiredCapabilities)

        // GeniusLocusKit refreshes the audit log, builds the row views, and mines.
        // No math is duplicated here.
        let rules = try await reads.mineAprioriRules(estate: estate,
                                                   thresholds: input.thresholds)
        return Output(rules: rules)
    }
}

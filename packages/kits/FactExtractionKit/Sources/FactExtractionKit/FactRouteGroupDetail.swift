import Foundation

/// One finder group's routing of a record, as the router decided it
/// (`FactFinderRouter.route`): the per-variant probabilities it read and the
/// output it produced. The router's inputs and decision, not a recomputation.
public struct FactRouteGroupDetail: Sendable, Equatable {
    /// The finder's name (`fact`, `factoid`).
    public let finder: String
    /// Variant id → per span (record order) → template → the variant's
    /// probability (the mean of its seed members', summed in seed order).
    public let variantProbabilities: [String: [[String: Double]]]
    /// The router's bins, send list and bitmaps for the record.
    public let output: FactRouterOutput
    public init(finder: String, variantProbabilities: [String: [[String: Double]]], output: FactRouterOutput) {
        self.finder = finder; self.variantProbabilities = variantProbabilities; self.output = output
    }
}

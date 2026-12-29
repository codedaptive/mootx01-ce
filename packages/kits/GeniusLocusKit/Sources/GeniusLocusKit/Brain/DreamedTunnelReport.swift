// The dream sink's report for one call: an outcome per candidate (R-284).

/// One outcome per candidate, in input order.
public struct DreamedTunnelReport: Sendable, Equatable {
    /// The outcomes, one per candidate, in input order.
    public let outcomes: [DreamedTunnelOutcome]

    /// Creates a report from its outcomes.
    public init(outcomes: [DreamedTunnelOutcome]) {
        self.outcomes = outcomes
    }
}

// ConvergenceReport.swift
//
// Push and pull counts that TwoEstateFixture.runConvergence(rounds:) returns.

/// Summary of the receipts returned during one `runConvergence(rounds:)` call.
public struct ConvergenceReport: Sendable, Equatable {
    /// Records pushed by estate A across the requested rounds.
    public let pushedA: Int
    /// Records pushed by estate B across the requested rounds.
    public let pushedB: Int
    /// Records counted as pulled by estate A's explicit pull cycles.
    public let pulledA: Int
    /// Records counted as pulled by estate B's explicit pull cycles.
    public let pulledB: Int
    /// Sum of both estates' pushed counts.
    public var totalPushed: Int { pushedA + pushedB }
    /// Sum of both estates' explicit-pull counts; excludes pulls inside `push()`.
    public var totalPulled: Int { pulledA + pulledB }
}

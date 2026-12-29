import Foundation
import LocusKit
import SubstrateML

/// Outcome tallies for the report's additive lines (M0 §7).
public struct ConflictSweepCounts: Sendable, Equatable {
    public var agreement = 0
    public var compatiblePlurality = 0
    public var historicalSuccession = 0
    public var provenContradiction = 0
    public var candidateReview = 0
    /// InvalidInput + Irrelevant — pairs the typed lane could not judge
    /// (report line `unknown_or_invalid` together with unparsed facts).
    public var unknownOrInvalid = 0

    public init() {}
}

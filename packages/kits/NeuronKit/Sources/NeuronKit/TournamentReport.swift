// TournamentReport.swift
//
// The result of `NeuronKit.runTournament` (Tournament.swift).

import Foundation
import GeniusLocusKit

/// The outcome of a tournament over a set of branches.
///
/// `winner` is advisory only (spec invariant I-16): the tournament
/// never promotes a branch. It is `nil` when every branch was
/// disqualified or the input set was empty.
public struct TournamentReport: Sendable, Equatable {
    /// The top-ranked survivor, or `nil` when there is no survivor.
    /// Advisory: the tournament performs no promotion.
    public let winner: BranchScore?
    /// Survivors ranked descending by `combinedScore`, ties broken by
    /// ascending branch identifier string. Excludes disqualified
    /// branches.
    public let ranking: [BranchScore]
    /// Branches excluded by the zero-silent-loss gate, each with its
    /// typed reason.
    public let disqualified: [DisqualifiedBranch]
    /// Caller-supplied evaluation instant (never read from the wall
    /// clock — the fleet determinism rule).
    public let evaluatedAt: Date
    /// Caller-supplied evaluation interval, passed through for the
    /// caller's record.
    public let interval: DateInterval

    /// Assemble a tournament report.
    /// - Parameters:
    ///   - winner: the advisory top survivor, or `nil`.
    ///   - ranking: survivors in descending score order.
    ///   - disqualified: gate-excluded branches.
    ///   - evaluatedAt: evaluation instant, recorded verbatim.
    ///   - interval: evaluation interval, recorded verbatim.
    public init(
        winner: BranchScore?,
        ranking: [BranchScore],
        disqualified: [DisqualifiedBranch],
        evaluatedAt: Date,
        interval: DateInterval
    ) {
        self.winner = winner
        self.ranking = ranking
        self.disqualified = disqualified
        self.evaluatedAt = evaluatedAt
        self.interval = interval
    }
}

// TournamentReport.swift
//
// Outcome of the end-of-day-tournament standing signal, returned by
// `GeniusLocusKit.endOfDayTournament(_:now:)`.

import Foundation
import LocusKit
import SubstrateML

/// Outcome of one end-of-day tournament pass.
public struct TournamentReport: Sendable, Equatable {
    /// Number of preference observations fed to the estimator (one per
    /// minute group with two or more distinct UUID targets).
    public let contests: Int

    /// Number of `recall_ratings` rows written by this pass.
    public let ratedDrawers: Int

    /// Creates a tournament report with the given observation and rating counts.
    public init(contests: Int, ratedDrawers: Int) {
        self.contests = contests
        self.ratedDrawers = ratedDrawers
    }
}

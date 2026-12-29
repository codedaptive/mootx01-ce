// DisqualificationReason.swift
//
// Why `NeuronKit.runTournament` (Tournament.swift) excluded a branch from ranking.

import Foundation
import GeniusLocusKit

/// Why a branch was excluded from tournament ranking.
///
/// Modelled as a typed enum so callers can switch on the reason and
/// recover the supporting count rather than parse a string. The single
/// case is the zero-silent-loss gate (invariant C-13): a
/// branch whose benchmark detected migration loss is disqualified.
public enum DisqualificationReason: Sendable, Equatable {
    /// The branch's benchmark reported a non-empty `notFoundInBranch`
    /// set — at least one origin-corpus concept was absent from branch
    /// recall (silent migration loss). `notFoundCount` is
    /// `BenchmarkReport.notFoundInBranch.count` at evaluation time.
    case silentLoss(notFoundCount: Int)
}

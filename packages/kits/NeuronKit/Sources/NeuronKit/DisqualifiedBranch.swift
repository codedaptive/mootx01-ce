// DisqualifiedBranch.swift
//
// A branch `NeuronKit.runTournament` (Tournament.swift) excluded, with the reason.

import Foundation
import GeniusLocusKit

/// A branch excluded from ranking by the zero-silent-loss gate.
///
/// Retained in the report (rather than dropped) so the disqualification
/// is visible and auditable, carrying the typed reason and the branch's
/// own `BenchmarkReport` for inspection.
///
/// `Equatable` is hand-written for the same reason as `BranchScore`:
/// `any BranchHandle` is not `Equatable`.
public struct DisqualifiedBranch: Sendable, Equatable {
    /// The disqualified branch.
    public let branch: any BranchHandle
    /// Why the branch was disqualified.
    public let reason: DisqualificationReason
    /// The branch's benchmark report, retained for inspection.
    public let report: BenchmarkReport

    /// Create a disqualification record.
    /// - Parameters:
    ///   - branch: the disqualified branch.
    ///   - reason: the typed disqualification reason.
    ///   - report: the branch's benchmark report.
    public init(branch: any BranchHandle, reason: DisqualificationReason, report: BenchmarkReport) {
        self.branch = branch
        self.reason = reason
        self.report = report
    }

    /// Equal when branch identity, reason, and report all match.
    public static func == (lhs: DisqualifiedBranch, rhs: DisqualifiedBranch) -> Bool {
        lhs.branch.branchID == rhs.branch.branchID
            && lhs.reason == rhs.reason
            && lhs.report == rhs.report
    }
}

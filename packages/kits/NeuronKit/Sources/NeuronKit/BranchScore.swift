// BranchScore.swift
//
// A surviving branch and its combined score in a `TournamentReport`.

import Foundation
import GeniusLocusKit

/// A surviving branch and its combined tournament score.
///
/// Carries the branch handle, that branch's full `BenchmarkReport` for
/// inspection, and the derived combined score
/// `recallOverlap * meanReciprocalRank` (both read from the report).
///
/// Not `Codable`: `BenchmarkReport` and `BranchHandle` are not Codable,
/// so a synthesized conformance is impossible and none is invented.
/// `Equatable` is hand-written because `any BranchHandle` is an
/// existential over a non-`Equatable`, reference-typed protocol; two
/// scores are equal when their branch identity, report, and score
/// match.
public struct BranchScore: Sendable, Equatable {
    /// The branch this score describes.
    public let branch: any BranchHandle
    /// The branch's recall-fidelity report (B-7).
    public let report: BenchmarkReport
    /// Combined ranking score: `report.recallOverlap *
    /// report.meanReciprocalRank`. Higher is better.
    public let combinedScore: Float

    /// Create a score for a surviving branch.
    /// - Parameters:
    ///   - branch: the branch being scored.
    ///   - report: the branch's benchmark report.
    ///   - combinedScore: the derived `recallOverlap *
    ///     meanReciprocalRank` product.
    public init(branch: any BranchHandle, report: BenchmarkReport, combinedScore: Float) {
        self.branch = branch
        self.report = report
        self.combinedScore = combinedScore
    }

    /// Equal when branch identity, report, and combined score all match.
    /// `branch` is compared by `branchID` because `any BranchHandle` is
    /// not itself `Equatable`.
    public static func == (lhs: BranchScore, rhs: BranchScore) -> Bool {
        lhs.branch.branchID == rhs.branch.branchID
            && lhs.report == rhs.report
            && lhs.combinedScore == rhs.combinedScore
    }
}

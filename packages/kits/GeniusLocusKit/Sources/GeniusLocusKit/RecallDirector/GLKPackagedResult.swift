// GLKPackagedResult.swift
//
// Part of the post-recall packager; GLKResultsPackager.swift's header gives
// the design constraints, response levels, confidence gate and row cutoff.

import Foundation
import LocusKit

/// The output of `GLKResultsPackager.package(...)`.
///
/// AriaMcpKit serializes this into the MCP response. The level field drives
/// the response shape: L0 = answer only, L1 = answer+rows, rowsOnly = rows only.
public struct GLKPackagedResult: Sendable {
    /// Which response shape was selected.
    public let level: GLKResponseLevel
    /// Optional answer block (nil for rowsOnly and when answer:"never").
    public let answerBlock: GLKAnswerBlock?
    /// Rows selected by the score-cliff cutoff (or all hits for rowsOnly).
    /// Empty for L0AnswerOnly.
    public let rows: [RecallHit]
    /// Total hits in the recall result (before cliff cutoff). Always set.
    public let totalCount: Int

    public init(level: GLKResponseLevel, answerBlock: GLKAnswerBlock?,
                rows: [RecallHit], totalCount: Int) {
        self.level = level
        self.answerBlock = answerBlock
        self.rows = rows
        self.totalCount = totalCount
    }
}

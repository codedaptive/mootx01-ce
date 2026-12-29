// DreamingCycleReport.swift
//
// What one cycle of `DreamingDaemon` (DreamingDaemon.swift) did.

import Foundation
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

/// What one dreaming cycle did. Returned by `triggerDreamingCycle` and
/// `pump` so callers (and conformance tests) can inspect the cycle
/// without reading the substrate back.
public struct DreamingCycleReport: Sendable, Equatable {

    /// The `now` the cycle ran at.
    public let tickedAt: Date

    /// Co-occurrence observations considered this cycle.
    public let candidatesConsidered: Int

    /// Proposals actually filed this cycle, in emission order; empty for ALPHA.
    public let proposalsEmitted: [ProposeFrame]

    /// Passing ALPHA pairs sent to the dream sink, in emission order.
    /// Empty for other cycle kinds; these are candidates, not storage outcomes.
    public let dreamedTunnelPairs: [DreamTunnelPair]

    /// Candidates suppressed as duplicates of an existing Tunnel or of a
    /// proposal already emitted in a prior cycle (step 5 + idempotency).
    public let suppressedDuplicates: Int

    /// Candidates that cleared duplicate suppression but failed the
    /// confidence or attempts gate (step 6).
    public let belowThreshold: Int

    /// Effective (post-EWC++) confidence by candidate key. Exposed so the
    /// EWC++ consolidation contract (step 4) is testable directly.
    public let candidateScores: [String: Float]

    /// Derived reward by recall-trace target (step 1). Exposed so C-15
    /// (reads `RecallTraceItem.used` as reward) is testable directly:
    /// used → 1.0, unused → 0.0.
    public let rewardByTarget: [RowID: Float]

    /// The single diary entry written this cycle (step 7).
    public let diaryEntry: DiaryEntry
}

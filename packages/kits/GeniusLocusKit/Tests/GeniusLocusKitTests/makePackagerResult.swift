// makePackagerResult.swift
// The GLKRecallResult fixture the GLKResultsPackagerTests files share; design
// notes in GLKResultsPackagerTests.swift.

import LocusKit
@testable import GeniusLocusKit

/// Build a minimal GLKRecallRequest for fixture use.
private let fixtureRequest = GLKRecallRequest(
    frame: RecallFrame(filterChain: []),
    mode: .locusOnly,
    scoring: .raw,
    limit: 20,
    fallback: .failClosed,
    origin: .internal
)

/// Build a minimal RecallPlan for fixture use.
private let fixturePlan = RecallPlan(
    effectiveMode: .locusOnly,
    frontierK: 64,
    weights: .uniform
)

/// Build a GLKRecallResult from hits.
///
/// m2 and m3 are derived from SpanRerankHit evidence on each hit; no
/// signalAgreement union profile is needed.
func makePackagerResult(hits: [RecallHit]) -> GLKRecallResult {
    return GLKRecallResult(
        request: fixtureRequest,
        plan: fixturePlan,
        unionProfile: nil,
        hits: hits,
        degradedStages: [],
        laneRanks: [:],
        queryLatticeAnchor: nil
    )
}

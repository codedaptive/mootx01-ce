// ReviewQueueRankingTests.swift
//
// ReviewQueueRanking's pure unit cases: model-family weight and queue order.

import Testing
@testable import GeniusLocusKit

@Suite("Review queue ranking")
struct ReviewQueueRankingTests {

    @Test("weight = distinct endorsers + model-family diversity bonus")
    func diversityBonus() {
        #expect(ReviewQueueRanking.modelFamily(of: "apple-onboard") == "apple")
        #expect(ReviewQueueRanking.modelFamily(of: "claude") == "claude")
        #expect(ReviewQueueRanking.modelFamily(of: "dream-adjudicator@1") == "dream")
        #expect(ReviewQueueRanking.modelFamily(of: "claude:haiku") == "claude")
        #expect(ReviewQueueRanking.endorsementWeight(endorserIDs: ["claude", "claude"]) == 1.0)
        #expect(ReviewQueueRanking.endorsementWeight(
            endorserIDs: ["claude", "claude:haiku"]) == 2.0)
        #expect(ReviewQueueRanking.endorsementWeight(
            endorserIDs: ["claude", "apple-onboard"]) == 3.0)
        #expect(ReviewQueueRanking.endorsementWeight(endorserIDs: []) == 0.0)
    }

    @Test("queue ranks tier first, endorsement weight second, recency third")
    func queueOrdering() {
        let ranked = ReviewQueueRanking.rank([
            ReviewQueueEntry(tunnelID: "t3-heavy", tier: 3, contested: false,
                             weight: 9.0, recencyISO: "2026-08-07T12:00:00Z"),
            ReviewQueueEntry(tunnelID: "t1-light", tier: 1, contested: false,
                             weight: 0.0, recencyISO: "2026-08-01T00:00:00Z"),
            ReviewQueueEntry(tunnelID: "t2-contested", tier: 2, contested: true,
                             weight: 1.0, recencyISO: "2026-08-02T00:00:00Z"),
            ReviewQueueEntry(tunnelID: "t2-heavy", tier: 2, contested: false,
                             weight: 5.0, recencyISO: "2026-08-07T12:00:00Z"),
            ReviewQueueEntry(tunnelID: "t2-b", tier: 2, contested: false,
                             weight: 2.0, recencyISO: "2026-08-03T00:00:00Z"),
            ReviewQueueEntry(tunnelID: "t2-a", tier: 2, contested: false,
                             weight: 2.0, recencyISO: "2026-08-03T00:00:00Z"),
        ])
        #expect(ranked.map(\.tunnelID) ==
            ["t1-light", "t2-contested", "t2-heavy", "t2-a", "t2-b", "t3-heavy"])
    }
}

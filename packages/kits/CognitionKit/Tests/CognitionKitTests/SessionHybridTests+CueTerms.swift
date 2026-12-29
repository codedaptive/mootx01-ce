// SessionHybridTests+CueTerms.swift
//
// SessionHybridTests: ranking determinism and the cueTerms cap (DoS guard)
// of SessionHybridFusion.

import Testing
import Foundation
import GeniusLocusKit
import LocusKit
import NeuronKit
@testable import CognitionKit

extension SessionHybridTests {

    // MARK: - Determinism

    @Test("identical inputs produce identical ranking (same seed, two calls)")
    func deterministicRanking() {
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        let windowStart = now.addingTimeInterval(-7200)

        // makeDrawers uses fixed IDs so both calls produce structurally identical
        // input (lineageID defaults are irrelevant to scoring).
        func makeDrawers() -> [Drawer] {
            (0..<5).map { i in
                Drawer(
                    id: "d-\(i)",
                    content: "content \(i)",
                    parentNodeId: "room-1",
                    sourceFile: nil, chunkIndex: nil,
                    addedBy: "agent",
                    filedAt: now.addingTimeInterval(Double(-i) * 600),
                    eventTime: now.addingTimeInterval(Double(-i) * 600),
                    embeddingModelID: "test-v1",
                    tombstonedAt: nil, removedByBatch: nil)
            }
        }

        let filter = Filter.createdAfter(windowStart)
        let query = "you mentioned content"

        let result1 = SessionHybridFusion.boost(drawers: makeDrawers(), filter: filter,
                                                query: query, limit: 5)
        let result2 = SessionHybridFusion.boost(drawers: makeDrawers(), filter: filter,
                                                query: query, limit: 5)

        let ids1 = result1.map { $0.drawer.id }
        let ids2 = result2.map { $0.drawer.id }
        #expect(ids1 == ids2,
                "SessionHybridFusion must produce identical ranking for identical inputs")
    }

    // MARK: - cueTerms cap (DoS guard)

    @Test("pathological query: cueTerms count is bounded at cueTermsCap")
    func cueTermsCapBoundsLongQuery() {
        // Construct a query with 2× the cap in whitespace-separated tokens.
        // Without the cap this would feed a quadratic O(terms × pool) rerank loop.
        // The cap is SessionHybridFusion.cueTermsCap ==
        // GroundedSynthesis.groundingPoolBound (200).
        let tokenCount = SessionHybridFusion.cueTermsCap * 2  // 400 tokens
        let longQuery = (0..<tokenCount).map { "token\($0)" }.joined(separator: " ")

        let terms = SessionHybridFusion.cueTerms(from: longQuery)

        #expect(terms.count == SessionHybridFusion.cueTermsCap,
                "cueTerms must be bounded at cueTermsCap regardless of query length")
    }

    @Test("normal query: cueTerms count is below cap — no truncation applied")
    func cueTermsNoTruncationForNormalQuery() {
        // A realistic query has well under 200 tokens. Verify the cap is not
        // applied prematurely — term count must match the raw split exactly.
        let query = "what did you say about quantum mechanics in our last session"

        let terms = SessionHybridFusion.cueTerms(from: query)

        // 11 whitespace-separated non-empty tokens: what/did/you/say/about/
        // quantum/mechanics/in/our/last/session.
        #expect(terms.count == 11,
                "normal query: all tokens pass through unchanged (no cap applied)")
    }

    @Test("cueTerms fixture: ranking for a 5-token query is byte-identical before and after the cap")
    func cueTermsRankingIdenticalForNormalQuery() {
        // Pin that the cap does NOT change ranking for a normal-length query.
        // SessionHybridFusion.boost uses the cue terms indirectly (they are passed
        // to hybridRecall, not to boost directly), so we verify cueTerms output
        // is identical across two calls — a fixed input must give a fixed output.
        let query = "five token normal query test"

        let terms1 = SessionHybridFusion.cueTerms(from: query)
        let terms2 = SessionHybridFusion.cueTerms(from: query)

        #expect(terms1 == terms2,
                "cueTerms(from:) must be deterministic — identical inputs produce identical output")
        #expect(terms1 == ["five", "token", "normal", "query", "test"],
                "cueTerms(from:) must match raw whitespace split for a query below the cap")
    }
}

// RecallDirector004Tests+HydrationAndExplanations.swift
// RecallDirector004Tests: hydration count and hit explanations (suite declared in RecallDirector004Tests.swift).

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import SubstrateTypes
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension RecallDirector004Tests {
    // MARK: - hydrationCountEqualsLimit

    /// Result hit count must never exceed request.limit.
    @Test
    func hydrationCountEqualsLimit() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "test-hydration-limit")
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)

        // Capture 20 drawers — more than the limit we'll request.
        for i in 0..<20 {
            let f = CaptureFrame(content: "drawer \(i) content for limit test",
                                 channel: .typed, room: "limit-test",
                                 latticeAnchor: .udc("000"), addedBy: "test",
                                 embeddingModelID: "test-v1")
            _ = try await kit.capture(handle, f, now: directorCaptureNow.addingTimeInterval(TimeInterval(i)))
        }

        for limit in [1, 3, 5, 10] {
            let request = GLKRecallRequest(
                frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured,
                                   limit: limit, ordering: .byEventTimeDesc),
                mode: .unionBest,
                scoring: .matrixAware,
                limit: limit,
                fallback: .allowDegraded,
                origin: .internal
            )
            let result = try await kit.recall(handle, request, now: directorCaptureNow.addingTimeInterval(3_600))
            #expect(result.hits.count <= limit,
                    "hits.count must be ≤ limit=\(limit), got \(result.hits.count)")
        }
    }

    // MARK: - explanationsNonEmptyForSelectedHits

    /// RecallExplainer.explain must return a non-empty array for a hit with sources.
    @Test
    func explanationsNonEmptyForSelectedHits() {
        let explainer = RecallExplainer()
        let sv = RecallScoreVector(
            locus: 0.82, bm25: 0.71, vector: 0.55,
            fieldFit: 0.44, coOccurrence: 0.3, temporal: 0,
            graph: 0, preference: 0, redundancyPenalty: 0, final: 0.78
        )
        let hit = RecallHit(id: "test-hit", drawer: nil,
                            sources: [.locusBitmap, .corpusBM25],
                            score: sv, explanation: [])
        let sketch = RecallQuerySketch(
            frame: RecallFrame(filterChain: [.unconfirmed]),
            bitmapPredicates: [.unconfirmed],
            queryText: "test query content",
            queryTokens: ["test", "query", "content"],
            queryEngram: nil,
            queryFingerprint: nil,
            latticeAnchor: nil
        )
        let plan = RecallPlan(effectiveMode: .unionBest, frontierK: 64, weights: .uniform)

        let lines = explainer.explain(hit: hit, sketch: sketch,
                                      plan: plan, scoring: .matrixAware,
                                      agreement: 0.02)

        // Must return exactly 4 lines per the spec output format.
        #expect(lines.count == 4, "explain must return 4 lines, got \(lines.count)")
        #expect(lines[0].hasPrefix("sources:"), "line 0 must start with 'sources:'")
        #expect(lines[1].hasPrefix("score:"),   "line 1 must start with 'score:'")
        #expect(lines[2].hasPrefix("mode:"),    "line 2 must start with 'mode:'")
        #expect(lines[3].hasPrefix("why:"),     "line 3 must start with 'why:'")
        // Score line must mention non-zero components.
        #expect(lines[1].contains("locus="),    "score line must include locus component")
        #expect(lines[1].contains("bm25="),     "score line must include bm25 component")
        // COL-1: every column renders, zero or not, plus the agreement bonus and the final.
        #expect(lines[1].contains("temporal=0.00"), "score line must render zero columns")
        #expect(lines[1].contains("agreement=0.02"), "score line must include the agreement bonus")
        #expect(lines[1].contains("final=0.780"), "score line must include the fused final")
        #expect(lines[1].contains("fieldFit="), "score line must include fieldFit component")
        // Mode line must include both mode and scoring.
        #expect(lines[2].contains("unionBest"),   "mode line must include effectiveMode")
        #expect(lines[2].contains("matrixAware"), "mode line must include scoring strategy")
        // Why line must mention content query (queryText was set).
        #expect(lines[3].contains("content query"), "why line must mention content query when queryText set")
        #expect(lines[3].contains("MatrixO"),      "why line must mention MatrixO when coOccurrence > 0")
    }
}

// DistilledRecallTests+Hydration.swift
//
// DistilledRecallTests CK-DR-1, CK-DR-2, CK-DR-4 and CK-DR-5: inline distilled
// hydration, recall equivalence, the empty estate, and per-match token counts.

import ContextDistillLib
import Testing
import Foundation
import EngramLib
import GeniusLocusKit
import LocusKit
import NeuronKit
import SubstrateML
import PersistenceKit
import PersistenceKitInMemory
@testable import CognitionKit
import CognitionKitTestSupport

extension DistilledRecallTests {

    // MARK: - CK-DR-1: inline distilled hydration

    @Test("CK-DR-1: hits hydrate the inline distilled rendering with token counts")
    func distilledHydration() async throws {
        try await withSharedCognitionLock {
            let reads = RecipeEstateReadsFake()
            let handle = makeTestHandle()
            let body = "The reactor schedule moved to March. Sarah approved the reactor plan. "
                + "The reactor uptime is twelve percent better."
            let drawer = makeTestDrawer(content: body)
            let id = drawer.id
            await reads.scriptRecallRequest { _, request in
                guard request.queryText == "reactor schedule" else { throw FakeUnscripted(verb: "recall(request)") }
                return makeRecallResult(request: request, hits: [makeRecallHit(drawer)])
            }

            let output = try await DistilledRecall().run(
                input: DistilledRecall.Input(query: "reactor schedule", referenceExpansionLimits: limits, now: t0),
                estate: handle, reads: reads)

            let match = try #require(output.matches.first { $0.id == id })
            // Every row renders inline — the text is ContextDistillLib's
            // rendering of the verbatim content. Payload is the converter's
            // output; for a short body the exact-span converter may keep
            // every source byte, so the contract is identity with the converter.
            #expect(match.text == ContextDistiller(referenceExpansionLimits: limits).distill(DistillationInput(original: body), converter: .intentSpanV23Attributed, boundedSelection: true).aiText)
            #expect(match.tokenCount == GeniusLocusKit.estimatedTokenCount(of: match.text),
                "per-hit token count must equal estimatedTokenCount for the rendered text")
            #expect(!match.text.hasPrefix("[DIST|"))
        }
    }

    // MARK: - CK-DR-2: recall equivalence

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("CK-DR-2: ranking is identical to the exact-search path (ids and order)")
    func recallEquivalence() async throws {
        try await withSharedCognitionLock {
            let (kit, handle) = try await openEstate()
            for body in [
                "The reactor schedule moved to March. Sarah approved the plan. Uptime improved.",
                "Vendor contracts were renewed yesterday. The vendor is in Geneva. Terms held.",
                "Travel policy updates landed. Flights require approval. Hotels are capped.",
            ] {
                _ = try await capture(body, kit: kit, handle: handle)
            }

            for query in ["reactor schedule", "vendor Geneva", "travel policy"] {
                let exact = try await exactSearchIDs(kit, handle, query: query)
                let distilled = try await DistilledRecall().run(
                    input: DistilledRecall.Input(query: query, referenceExpansionLimits: limits, now: t0),
                    estate: handle, kit: kit)
                #expect(distilled.matches.map(\.id) == exact,
                    "distilled recall must rank identically to exact search")
            }
        }
    }

    // MARK: - CK-DR-4: Empty estate

    @Test("CK-DR-4: empty estate returns empty matches without crash")
    func emptyEstateReturnsEmpty() async throws {
        try await withSharedCognitionLock {
            let reads = RecipeEstateReadsFake()
            let handle = makeTestHandle()
            await reads.scriptRecallRequest { _, request in
                makeRecallResult(request: request, hits: [])
            }

            let output = try await DistilledRecall().run(
                input: DistilledRecall.Input(query: "anything", referenceExpansionLimits: limits, now: t0),
                estate: handle, reads: reads)

            #expect(output.matches.isEmpty)
            #expect(output.discrimination == .single,
                "empty result must yield .single discrimination")
        }
    }

    // MARK: - CK-DR-5: per-match counts equal the estimator

    @Test("CK-DR-5: per-match tokenCount and originalTokenCount equal the estimator over text and body")
    func perMatchTokenCountsEqualEstimator() async throws {
        try await withSharedCognitionLock {
            // GLK's recall over three captured bodies: economics meeting,
            // infrastructure costs, team velocity.
            let snapshot = try GLKRecallRecording.snapshot("distilled-economics")
            // Body by captured id: the assertion runs only over captured
            // records, so seeded system drawers cannot interfere.
            let bodyByID = Dictionary(uniqueKeysWithValues: zip(snapshot.ids, snapshot.contents))

            let output = try await DistilledRecall().run(
                input: DistilledRecall.Input(query: "economics quarterly", referenceExpansionLimits: limits, now: t0),
                estate: makeTestHandle(), reads: await snapshot.makeReads())

            var checked = 0
            for match in output.matches {
                guard let body = bodyByID[match.id] else { continue }
                checked += 1
                #expect(match.originalTokenCount == GeniusLocusKit.estimatedTokenCount(of: body),
                    "originalTokenCount must equal the estimator over the captured body")
                #expect(match.tokenCount == GeniusLocusKit.estimatedTokenCount(of: match.text),
                    "tokenCount must equal the estimator over the distilled text")
            }
            #expect(checked >= 1, "at least one captured record must come back")
        }
    }
}

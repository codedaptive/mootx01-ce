// SubSpanScoringSwitchTests.swift
//
// The unionBest step 5.8 sub-span refinement runs only when the request
// says so: `GLKRecallRequest.subSpanScoring` is `.off` unless the caller
// turns it on. Swift twin of rust/tests/sub_span_scoring_switch.rs.
//
// Tests:
//   1. offNeverReachesTheEngine — 4 ingested records with one window each,
//      a window budget of 2 set through the test seam, switch off: no
//      `subSpan.budget` stage and no `subSpan:budget` token, which the engine
//      would have recorded had it been called.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("Sub-span scoring switch", .serialized)
struct SubSpanScoringSwitchTests {

    /// An estate with every body captured and the first `ingested` of them
    /// also indexed in an attached corpus registered on the estate. The
    /// deterministic model gives the corpus a hashed float lane, so sub-span
    /// windows can be scored without a real encoder. No vector store is
    /// registered; the whole-record float lane over the corpus fills the dense
    /// column for ingested bodies, and a body outside the corpus stays at 0.
    private func openEstate(
        bodies: [String], ingested: Int
    ) async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-sub-span-switch")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        for (i, text) in bodies.enumerated() {
            let frame = CaptureFrame(
                content: text, channel: .typed, room: "sub-span-switch",
                latticeAnchor: .udc("000"), addedBy: "sub-span-switch",
                embeddingModelID: "test-model-v1")
            let drawer = try await kit.capture(handle, frame, now: now.addingTimeInterval(TimeInterval(i)))
            if i < ingested {
                try await corpus.indexContent(id: drawer.id, now: now)
            }
        }
        try await kit.registerCorpus(corpus, for: handle)
        return (kit, handle)
    }

    private func request(
        query: String, limit: Int, subSpanScoring: GLKSubSpanScoring
    ) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed], hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: limit,
            fallback: .failClosed, queryText: query, origin: .internal,
            subSpanScoring: subSpanScoring)
    }

    @Test("off never reaches the engine, even over a pool that would exhaust the window budget")
    func offNeverReachesTheEngine() async throws {
        let count = 4
        let bodies = (0..<count).map {
            UnionBestBudgetStagesTests.longBody($0, scalars: 80)
        }
        let (kit, handle) = try await openEstate(bodies: bodies, ingested: count)
        await kit.setSubSpanWindowBudgetForTests(2)
        let result = try await withIntellectusLock(exclusive: false) {
            try await kit.recall(
                handle, request(query: UnionBestBudgetStagesTests.query, limit: count, subSpanScoring: .off), now: testSupportEstateInstant)
        }
        #expect(!result.hits.isEmpty)
        #expect(!result.degradedStages.contains("subSpan.budget"),
                "switch off: four windows were never offered to the two-window budget; stages: \(result.degradedStages)")
        let flagged = result.hits.filter { hit in
            hit.explanation.contains { $0.hasPrefix("score:") && $0.contains(" subSpan:budget") }
        }.count
        #expect(flagged == 0, "no hit carries the budget token when the step does not run")
    }
}

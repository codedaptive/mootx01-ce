// UnionBestBudgetStagesTests.swift
//
// The unionBest step 5.8 sub-span window budget from the 2026-09-07 security
// scan, end to end, the Swift twin of rust/tests/union_best_budget_stages.rs:
// a pool whose windows exceed the coordinator's `subSpanBudget` records the stage
// `subSpan.budget` and the hits the budget left unscored carry the explainer
// token `subSpan:budget`.
//
// Tests:
//   1. recallRecordsTheSubSpanBudgetStage — 4 ingested records with one
//      window each, a window budget of 2 set through the test seam, full
//      hydration, limit 4: the stage `subSpan.budget` is recorded and the
//      unscored hits carry `subSpan:budget`.

import Testing
import Foundation
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("UnionBest budget stages", .serialized)
struct UnionBestBudgetStagesTests {

    static let query = "quarterly budget review meeting notes finance team"

    /// A body of about `scalars` scalars that opens with the query terms and
    /// continues with filler drawn from a sixteen-word vocabulary. The window
    /// count grows with the token count, so the sub-span budget sees a long
    /// record, while the BM25 posting lists stay small: the in-memory row
    /// store's upsert is a linear scan, and a body of thousands of distinct
    /// tokens made one ingest cost seconds in a debug build.
    static func longBody(_ index: Int, scalars: Int) -> String {
        var body = "\(query) item \(index)"
        var word = 0
        while body.unicodeScalars.count < scalars {
            body += " " + Self.filler[word % Self.filler.count]
            word += 1
        }
        return body
    }

    static let filler = [
        "alpha", "bravo", "charlie", "delta", "echo", "foxtrot", "golf", "hotel",
        "india", "juliet", "kilo", "lima", "mike", "november", "oscar", "papa",
    ]

    /// An estate for the end-to-end stage tests: `count` drawers whose bodies
    /// `body(i)` gives, the first `ingested` of them also indexed in an
    /// attached corpus registered on the estate.
    private func openEstate(
        count: Int, ingested: Int, body: (Int) -> String
    ) async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "owner-budget-stages")
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        // The deterministic model (the Rust twin's `Deterministic`) provides
        // a hashed float lane without a real encoder.
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        for i in 0..<count {
            let text = body(i)
            let frame = CaptureFrame(
                content: text, channel: .typed, room: "budget-stages",
                latticeAnchor: .udc("000"), addedBy: "budget-stages",
                embeddingModelID: "test-model-v1")
            let drawer = try await kit.capture(handle, frame, now: now.addingTimeInterval(TimeInterval(i)))
            if i < ingested {
                try await corpus.indexContent(id: drawer.id, now: now)
            }
        }
        try await kit.registerCorpus(corpus, for: handle)
        return (kit, handle)
    }

    private func fullRequest(limit: Int, query: String? = UnionBestBudgetStagesTests.query) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(
                filterChain: [.unconfirmed], hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: limit,
            fallback: .failClosed, queryText: query, origin: .internal,
            // The budget stage only exists with the step 5.8 switch on.
            subSpanScoring: .on)
    }

    @Test("a recall over ingested records records the sub-span budget stage and marks the unscored hits")
    func recallRecordsTheSubSpanBudgetStage() async throws {
        // Four single-window records exceed the two-window budget; limit 4
        // returns both scored and unscored candidates.
        let count = 4
        let (kit, handle) = try await openEstate(count: count, ingested: count) {
            Self.longBody($0, scalars: 80)
        }
        await kit.setSubSpanWindowBudgetForTests(2)
        let result = try await withIntellectusLock(exclusive: false) {
            try await kit.recall(handle, fullRequest(limit: count), now: testSupportEstateInstant)
        }
        #expect(!result.hits.isEmpty, "the bounded recall still answers")
        #expect(result.degradedStages.contains("subSpan.budget"),
                "the two-window budget truncated a pool of four windows; stages: \(result.degradedStages)")
        let flagged = result.hits.filter { hit in
            hit.explanation.contains { $0.hasPrefix("score:") && $0.contains(" subSpan:budget") }
        }.count
        #expect(flagged > 0, "every candidate is returned at limit \(count), so the unscored ones carry the explainer token")
        #expect(flagged < result.hits.count, "the budget scored the first candidates")
    }
}

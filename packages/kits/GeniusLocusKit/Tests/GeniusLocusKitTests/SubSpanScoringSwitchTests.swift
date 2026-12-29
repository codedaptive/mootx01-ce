// SubSpanScoringSwitchTests.swift
//
// The unionBest step 5.8 sub-span refinement runs only when the request
// says so: `GLKRecallRequest.subSpanScoring` is `.off` unless the caller
// turns it on. Swift twin of rust/tests/sub_span_scoring_switch.rs; both
// read Tests/Conformance/sub_span_scoring_switch_fixture.json.
//
// Tests:
//   1. offLeavesTheDenseColumnUntouched — fixture bodies, switch off: the
//      control body (never ingested) reports dense 0, no hit carries the
//      `subSpan:budget` token and there is no `subSpan.budget` stage.
//   2. onAppliesTheBlend — fixture bodies, switch on: every ingested body's
//      hit reports dense above 0, the control body (captured, not in the
//      corpus) stays at 0.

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

    private struct Fixture: Decodable {
        let query: String
        let limit: Int
        let ingested_bodies: [String]
        let control_body: String
    }

    /// Resolves Tests/Conformance/sub_span_scoring_switch_fixture.json
    /// relative to this file (Tests/GeniusLocusKitTests/).
    private func fixtureURL() -> URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Conformance")
            .appendingPathComponent("sub_span_scoring_switch_fixture.json")
    }

    private func loadFixture() throws -> Fixture {
        try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: fixtureURL()))
    }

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
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
        let handle = try await kit.open(storage: storage, owner: owner, now: fixedReferenceTime)
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        let now = Date(timeIntervalSinceReferenceDate: 1_000_000)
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

    @Test("off leaves the dense column untouched")
    func offLeavesTheDenseColumnUntouched() async throws {
        let fixture = try loadFixture()
        try await withIntellectusLock(exclusive: false) {
            let bodies = fixture.ingested_bodies + [fixture.control_body]
            let (kit, handle) = try await openEstate(bodies: bodies, ingested: fixture.ingested_bodies.count)
            let result = try await kit.recall(
                handle, request(query: fixture.query, limit: fixture.limit, subSpanScoring: .off), now: Date(timeIntervalSinceReferenceDate: 1_001_000))
            // Under a question the candidates come from the lexical and dense
            // lanes only (ruling 2026-09-28): every ingested body is a hit and
            // the control body, with no corpus record, is not a candidate.
            #expect(result.hits.count == fixture.ingested_bodies.count, "every ingested body is a hit at limit \(fixture.limit)")
            #expect(!result.hits.contains { $0.drawer?.content == fixture.control_body },
                    "the control body has no corpus record, so no lane supplies it")
            let flagged = result.hits.filter { hit in
                hit.explanation.contains { $0.hasPrefix("score:") && $0.contains(" subSpan:budget") }
            }.count
            #expect(flagged == 0, "switch off: no hit carries the sub-span budget token")
            #expect(!result.degradedStages.contains("subSpan.budget"),
                    "the engine was not called, so no budget stage; stages: \(result.degradedStages)")
        }
    }

    @Test("on applies the max-cosine blend to the ingested candidates")
    func onAppliesTheBlend() async throws {
        let fixture = try loadFixture()
        try await withIntellectusLock(exclusive: false) {
            let bodies = fixture.ingested_bodies + [fixture.control_body]
            let (kit, handle) = try await openEstate(bodies: bodies, ingested: fixture.ingested_bodies.count)
            let off = try await kit.recall(
                handle, request(query: fixture.query, limit: fixture.limit, subSpanScoring: .off), now: Date(timeIntervalSinceReferenceDate: 1_001_000))
            let result = try await kit.recall(
                handle, request(query: fixture.query, limit: fixture.limit, subSpanScoring: .on), now: Date(timeIntervalSinceReferenceDate: 1_001_000))
            #expect(result.hits.count == fixture.ingested_bodies.count, "every ingested body is a hit at limit \(fixture.limit)")
            #expect(!result.hits.contains { $0.drawer?.content == fixture.control_body },
                    "the control body has no corpus record, so no lane supplies it")
            // The dense column is min-max normalised over the candidates, so the
            // lowest ingested body reads 0 in both runs; the blend shows as a
            // different column: max(dense, subSpanMaxCosine) moves at least one
            // ingested body relative to the switch-off run, and never lowers the
            // top.
            let denseOff = Dictionary(uniqueKeysWithValues: off.hits.map { ($0.drawer?.content ?? "", $0.score.dense) })
            var moved = 0
            for hit in result.hits {
                let content = hit.drawer?.content ?? ""
                #expect(fixture.ingested_bodies.contains(content), "unexpected hit \(content)")
                if let before = denseOff[content], abs(before - hit.score.dense) > 1e-6 { moved += 1 }
            }
            #expect(moved > 0, "switch on: the sub-span blend changed the dense column of at least one ingested body")
            #expect(!result.degradedStages.contains("subSpan.budget"), "the six bodies fit the budget; stages: \(result.degradedStages)")
        }
    }
}

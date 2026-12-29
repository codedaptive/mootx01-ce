// CrossEncoderStageDirectorTests+StrictTranscript.swift
//
// CrossEncoderStageDirectorTests: the strict-transcript directive, its evidence and its
// refusals before the classifier
// (suite declared in CrossEncoderStageDirectorTests.swift; fakes in CrossEncoderStageTests.swift).

import Foundation
import Testing
import LocusKit
import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

extension CrossEncoderStageDirectorTests {

    // slow: transcript eligibility and typed unavailable evidence are checked through real recall of the shared 200-row golden-input estate.
    @Test("strict transcript directive propagates typed unavailable evidence")
    func strictTranscriptUnavailable() async throws {
        let (kit, handle) = try await openEstate(
            owner: "ce-strict-unavailable",
            legacyTranscriptContent: true
        )
        try await kit.provisionCrossEncoderLimits(pool: 8, head: 4, spans: 1, for: handle)
        let result = try await kit.recall(handle, request(directive: .strictTranscript()), now: Self.t0.addingTimeInterval(3_600))
        let report = try #require(result.crossEncoder)
        let outcome = try #require(result.strictTranscriptRerank)
        #expect(report.status == .degraded)
        #expect(outcome.status == .unavailable)
        #expect(outcome.reason == .activeEncoderUnavailable)
        #expect(outcome == report.strictTranscript)
        #expect(outcome.policyVersion == StrictTranscriptRerankOutcome.policyVersion)
        #expect(CrossEncoderProfile.minilmL6Revision == "233902d25c440f23af6f7d6e94d2946bac0bee0a")
        #expect((report.pool, report.head, report.spans) == (50, 30, 3))
        #expect(result.hits.count == 20)
    }

    @Test("strict scorer receives the original whitespace and newline query bytes")
    func strictQueryPreservesRawBytes() async throws {
        let fixture = try await strictStageFixture()
        let rawQuery = "  alpha\n"
        let log = ScoreLog()
        await fixture.kit.registerPairScorer(
            FakePairScorer(favored: "alpha", log: log, failing: false), for: fixture.handle)
        let result = await fixture.kit.scoreCrossColumn(
            handle: fixture.handle, request: strictRequest(query: rawQuery),
            directive: .strictTranscript(), profile: .minilmL6,
            limits: CrossEncoderLimits(profile: .minilmL6), candidates: [fixture.hit], now: Date(timeIntervalSince1970: 1_790_000_000))
        let outcome = try #require(result.report.strictTranscript)
        #expect(result.report.status == .applied)
        #expect(await log.calls.map(\.query) == [rawQuery])
        #expect(outcome.classifierProfileID == CrossEncoderProfile.minilmL6.modelID)
        #expect(outcome.classifierModelRevision == CrossEncoderProfile.minilmL6Revision)
        #expect(outcome.encoderModelID == EncoderModelSeed.modelID)
        #expect(outcome.encoderModelVersion == EncoderModelSeed.modelVersion)
        #expect((outcome.validatedPoolLimit, outcome.validatedHeadLimit,
                 outcome.validatedSpansLimit, outcome.validatedRRFK) == (50, 30, 3, 60))
        #expect(outcome.servingGeneration == 0 && outcome.freshnessVerified)
    }

    @Test("strict rerank filters mixed pools and refuses an all-ineligible pool before the classifier")
    func strictIneligibleContentRefusesBeforeClassifier() async throws {
        let fixture = try await strictStageFixture()
        let log = ScoreLog()
        await fixture.kit.registerPairScorer(
            FakePairScorer(favored: "alpha", log: log, failing: false), for: fixture.handle)
        let prose = Drawer(content: "The report begins with an editorial note.\nUser: alpha",
                           parentNodeId: "room", addedBy: "test", filedAt: Self.t0,
                           embeddingModelID: "test-model-v1")
        let ineligible = RecallHit(id: prose.id, drawer: prose, sources: [.locusBitmap],
                                   score: .locus(1), explanation: [])
        let result = await fixture.kit.scoreCrossColumn(
            handle: fixture.handle, request: strictRequest(query: "alpha"),
            directive: .strictTranscript(), profile: .minilmL6,
            limits: CrossEncoderLimits(profile: .minilmL6), candidates: [fixture.hit, ineligible], now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(result.report.status == .applied)
        #expect(Array(result.logits.keys) == [fixture.hit.id])
        #expect(result.eligible == [fixture.hit.id])
        #expect(await log.calls.count == 1)

        let refused = await fixture.kit.scoreCrossColumn(
            handle: fixture.handle, request: strictRequest(query: "alpha"),
            directive: .strictTranscript(), profile: .minilmL6,
            limits: CrossEncoderLimits(profile: .minilmL6), candidates: [ineligible], now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(refused.logits.isEmpty)
        #expect(refused.eligible?.isEmpty == true)
        #expect(refused.report.status == .degraded)
        #expect(refused.report.strictTranscript?.reason == .ineligibleTranscript)
        #expect(await log.calls.count == 1)
    }

    @Test("strict transcript provenance admission runs before classifier exposure")
    func strictCaptureProvenanceAdmission() async throws {
        let fixture = try await strictStageFixture()
        let log = ScoreLog()
        await fixture.kit.registerPairScorer(
            FakePairScorer(favored: "alpha", log: log, failing: false), for: fixture.handle)
        let original = try #require(fixture.hit.drawer)
        for raw in [Int64(0), 16, 32, 48, 63] {
            let drawer = Drawer(
                id: original.id, content: original.content,
                parentNodeId: original.parentNodeId, addedBy: "test", filedAt: Self.t0,
                embeddingModelID: "test-model-v1", provenance: raw << 30)
            let hit = RecallHit(id: drawer.id, drawer: drawer, sources: [.locusBitmap],
                                score: .locus(1), explanation: [])
            let result = await fixture.kit.scoreCrossColumn(
                handle: fixture.handle, request: strictRequest(query: "alpha"),
                directive: .strictTranscript(), profile: .minilmL6,
                limits: CrossEncoderLimits(profile: .minilmL6), candidates: [hit], now: Date(timeIntervalSince1970: 1_790_000_000))
            if raw == 0 || raw == 16 {
                #expect(result.report.status == .applied)
                #expect(Array(result.logits.keys) == [original.id])
            } else {
                #expect(result.logits.isEmpty)
                #expect(result.eligible?.isEmpty == true)
                #expect(result.report.strictTranscript?.reason == .ineligibleTranscript)
                #expect(await log.calls.count == 2)
            }
        }
        #expect(await log.calls.count == 2)
    }

    @Test("strict rerank refuses a partial Synapse snapshot with one malformed row")
    func strictMalformedSpanSnapshotRefuses() async throws {
        let fixture = try await strictStageFixture()
        let record = GeniusLocusKit.defaultEncoderModelRow(isActive: true)
        _ = try await fixture.store.storage.rowStore.delete(
            table: "vectors",
            where: .and([
                .eq(Column(table: "vectors", name: "item_id"), .text(fixture.hit.id)),
                .eq(Column(table: "vectors", name: "model_id"), .text(record.modelID)),
                .eq(Column(table: "vectors", name: "vector_index"), .int(1)),
                .eq(Column(table: "vectors", name: "kind"), .int(Int64(VectorKind.int8.rawValue))),
                .eq(Column(table: "vectors", name: "generation"), .int(0)),
            ]))
        _ = try await fixture.store.storage.rowStore.insert(table: "vectors", values: [
            "id": .uuid(UUID()), "item_id": .text(fixture.hit.id), "vector_index": .int(1),
            "model_id": .text(record.modelID), "model_version": .text(record.modelVersion),
            "kind": .int(Int64(VectorKind.int8.rawValue)), "dim": .int(384),
            "payload": .blob(Data(repeating: 1, count: 384)), "scale": .float(0.01),
            "filed_at": .timestamp(Self.t0), "ext": .text("bad-ext"), "generation": .int(0),
        ])
        await fixture.kit.registerPairScorer(
            FakePairScorer(favored: "alpha", log: ScoreLog(), failing: false), for: fixture.handle)
        let result = await fixture.kit.scoreCrossColumn(
            handle: fixture.handle, request: strictRequest(query: "alpha"),
            directive: .strictTranscript(), profile: .minilmL6,
            limits: CrossEncoderLimits(profile: .minilmL6), candidates: [fixture.hit], now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(result.report.strictTranscript?.reason == .spansStaleOrMalformed)
        #expect(result.report.status == .degraded)
    }

    @Test("strict rerank refuses when the Synapse serving generation changes while scoring")
    func strictServingGenerationFlipRefuses() async throws {
        let fixture = try await strictStageFixture()
        let record = GeniusLocusKit.defaultEncoderModelRow(isActive: true)
        await fixture.kit.registerPairScorer(
            GenerationFlippingPairScorer(store: fixture.store, modelID: record.modelID), for: fixture.handle)
        let result = await fixture.kit.scoreCrossColumn(
            handle: fixture.handle, request: strictRequest(query: "alpha"),
            directive: .strictTranscript(), profile: .minilmL6,
            limits: CrossEncoderLimits(profile: .minilmL6), candidates: [fixture.hit], now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(result.report.strictTranscript?.reason == .servingStateChanged)
        #expect(result.report.status == .degraded)
    }
}

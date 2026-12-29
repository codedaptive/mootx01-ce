import Foundation
import Testing
import CorpusKit
import SynapseKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

// SpanEncoderDeadLaneTests: fatal and transient query errors during recall and span rerank.

extension SpanEncoderDeadLaneTests {
    @Test func fatalQueryDuringRecallKeepsLexicalHits() async throws {
        let (kit, handle, _, _) = try await makeKit(owner: "dead-recall")
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: "quartz harbor supply ledger", channel: .typed, room: "dead-recall",
            latticeAnchor: .udc("000"), addedBy: "dead-recall", embeddingModelID: "test-model-v1"),
            now: Date(timeIntervalSince1970: 1_750_000_000))
        #expect(try await corpus.indexContent(id: drawer.id, now: Date(timeIntervalSince1970: 1_750_000_000)))
        try await kit.registerCorpus(corpus, for: handle)
        let encoder = ScriptedSpanEncoder(failure: .deadlineExceeded("query late"))
        await kit.installSpanEncoderMaker { _, _, _, _ in encoder }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: true)
        #expect(await kit.isSpanRerankRegistered(for: handle))
        let request = GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .structured, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 10, fallback: .allowDegraded,
            queryText: "quartz harbor", origin: .internal,
            recallShape: RecallShape(formula: RecallFormula.weighted.rawValue))
        let result = try await kit.recall(handle, request, now: Date(timeIntervalSince1970: 1_750_000_000))
        #expect(result.hits.contains { $0.id == drawer.id })
        #expect(await encoder.queries == ["quartz harbor"])
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) != nil)
        #expect(await kit.isSpanRerankRegistered(for: handle) == false)
        let after = try await kit.recall(handle, request, now: Date(timeIntervalSince1970: 1_750_000_000))
        #expect(after.hits.contains { $0.id == drawer.id })
        #expect(await encoder.queries == ["quartz harbor"])
        try await kit.close(handle)
    }

    @Test func fatalQueryUnregistersSpanRerank() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.setTestEncoderEnvironment([:])
        await kit.setTestEncoderBatchRead { _ in 8 }
        await kit.installSpanEncoderMaker { spec, _, _, _ in
            ScriptedSpanEncoder(spec: spec, failure: .deadlineExceeded("query late"))
        }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        let encoder = try #require(await kit.registeredSpanEncoder(for: handle))
        await kit.registerSpanRerank(DeadLaneRerankEncoder(), spanVectors: DeadLaneSpanVectors(), head: 1, for: handle)
        #expect(await kit.isSpanRerankRegistered(for: handle))
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
        await #expect(throws: EncoderError.deadlineExceeded("query late")) { try await encoder.encodeQuery("query") }
        #expect(await kit.isSpanRerankRegistered(for: handle) == false)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) != nil)
    }

    @Test func nonFatalQueryKeepsSpanRerankRegistered() async throws {
        let kit = GeniusLocusKit()
        let handle = try await kit.openFakeEstate(spec: .floor)
        await kit.setTestEncoderEnvironment([:])
        await kit.setTestEncoderBatchRead { _ in 8 }
        await kit.installSpanEncoderMaker { spec, _, _, _ in
            ScriptedSpanEncoder(spec: spec, failure: .loadFailed("x"))
        }
        await kit.setModelDirectoryResolver(DeadLaneDirectory())
        await kit.activateSpanEncoder(for: handle, seedIfAbsent: false)
        let encoder = try #require(await kit.registeredSpanEncoder(for: handle))
        await kit.registerSpanRerank(DeadLaneRerankEncoder(), spanVectors: DeadLaneSpanVectors(), head: 1, for: handle)
        #expect(await kit.isSpanRerankRegistered(for: handle))
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
        await #expect(throws: EncoderError.loadFailed("x")) { try await encoder.encodeQuery("query") }
        #expect(await kit.isSpanRerankRegistered(for: handle))
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
    }
}

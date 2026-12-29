// CrossEncoderStageDirectorTests.swift
//
// The "director" cases (listed in the CrossEncoderStageTests.swift header): the suite
// declaration, its estate and request helpers, and the nil, bypass and apply cases.
// The cases are in this file; the fakes are in CrossEncoderStageTests.swift.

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

@Suite("Cross-encoder stage in recall", .serialized)
struct CrossEncoderStageDirectorTests {

    static let t0 = Date(timeIntervalSince1970: 1_700_000_000)

    /// Recall uses 200 drawers; every fourth carries the query terms at differing
    /// lengths and every drawer carries a unique `tag<i>zz` scorer token. Direct
    /// column and lifecycle tests request no corpus: their candidates are explicit.
    func openEstate(
        owner ownerID: String,
        drawers: Int = 200,
        legacyTranscriptContent: Bool = false
    ) async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: ownerID)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.t0)
        guard drawers > 0 else { return (kit, handle) }
        let corpus = try await attachedCorpus(
            kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
        for i in 0..<drawers {
            let padding = (0..<(i % 9 + 1)).map { "filler\($0 + i)" }.joined(separator: " ")
            let baseContent = i % 4 == 0
                ? "ledger note tag\(i)zz \(padding) reconciled by clerk \(i % 13)"
                : "invoice archive tag\(i)zz \(padding) filed by assistant \(i % 11)"
            let content = legacyTranscriptContent
                ? "User: \(baseContent)\nAssistant: acknowledged tag\(i)zz"
                : baseContent
            let frame = CaptureFrame(content: content, channel: .typed, room: "cross-stage-tests",
                                     latticeAnchor: .udc("000"), addedBy: "cross-stage-tests",
                                     embeddingModelID: "test-model-v1")
            let drawer = try await kit.capture(handle, frame, now: Self.t0.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        return (kit: kit, handle: handle)
    }

    func request(limit: Int = 20, query: String? = "ledger reconciled clerk", frontierK: Int? = nil, directive: RerankDirective?) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [], hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: limit,
            fallback: .failClosed, queryText: query, origin: .internal,
            frontierK: frontierK, rerankDirective: directive)
    }

    func strictStageFixture() async throws -> (
        kit: GeniusLocusKit, handle: EstateHandle, store: VectorStore, hit: RecallHit
    ) {
        // Only this transcript and its three span rows enter scoreCrossColumn;
        // an unrelated 200-row recall pool cannot affect any strict-stage assertion.
        let (kit, handle) = try await openEstate(owner: "ce-strict-fixture-\(UUID().uuidString)", drawers: 0)
        let content = "User:\nalpha beta gamma delta epsilon zeta\nThe LME receipt remains attached.\n\nAssistant: eta theta iota kappa lambda mu\nI will retain the original query bytes."
        let drawer = try await kit.capture(handle, CaptureFrame(
            content: content, channel: .typed, room: "cross-stage-tests",
            latticeAnchor: .udc("000"), addedBy: "cross-stage-tests",
            embeddingModelID: "test-model-v1"), now: Self.t0)
        let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vectorStorage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: vectorStorage)
        let record = GeniusLocusKit.defaultEncoderModelRow(isActive: true)
        let encoder = FixedStrictSpanEncoder(spec: EncoderModelSpec(row: record))
        try await kit.seedDefaultEncoderModelIfAbsent(for: handle)
        await kit.registerSpanEncoder(encoder, for: handle)
        await kit.registerSpanRerank(
            SpanEncoderQuerySeam(encoder: encoder),
            spanVectors: SynapseSpanVectorReader(store: store), for: handle)
        let contentVersion = SpanContentVersion.fnv1a64(content)
        try await store.writeSpanVectors(itemID: drawer.id, modelID: record.modelID,
                                         modelVersion: record.modelVersion, spans: [
            SpanVectorInput(index: 0, int8: Array(repeating: 1, count: 384), scale: 0.01,
                            startWord: 0, endWord: 4, contentVersion: contentVersion),
            SpanVectorInput(index: 1, int8: Array(repeating: 1, count: 384), scale: 0.01,
                            startWord: 4, endWord: 8, contentVersion: contentVersion),
            SpanVectorInput(index: 2, int8: Array(repeating: 1, count: 384), scale: 0.01,
                            startWord: 8, endWord: 12, contentVersion: contentVersion),
        ], filedAt: Self.t0)
        let hit = RecallHit(id: drawer.id, drawer: drawer, sources: [.locusBitmap],
                            score: .locus(1), explanation: [])
        return (kit, handle, store, hit)
    }

    func strictRequest(query: String) -> GLKRecallRequest {
        request(limit: 1, query: query, directive: .strictTranscript())
    }

    /// The page an apply widens to: the pool as the limit, at the frontier the
    /// caller's own limit-20 request computes (`min(max(20 × 4, 64), 256)`).
    func poolPage(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> GLKRecallResult {
        try await kit.recall(handle, request(limit: 50, frontierK: 80, directive: nil), now: Self.t0.addingTimeInterval(3_600))
    }

    // slow: nil and bypass orders are compared on the shared 200-row golden-input estate, without changing its recall pool.
    @Test("nil is byte-identical and carries no report; bypass only attaches a report")
    func nilAndBypass() async throws {
        let (kit, handle) = try await openEstate(owner: "ce-nil")
        let plain = try await kit.recall(handle, request(directive: nil), now: Self.t0.addingTimeInterval(3_600))
        #expect(plain.hits.count >= 20)
        #expect(plain.crossEncoder == nil)
        let again = try await kit.recall(handle, request(directive: nil), now: Self.t0.addingTimeInterval(3_600))
        #expect(again.hits.map(\.id) == plain.hits.map(\.id))
        let bypass = try await kit.recall(handle, request(directive: .bypass(reason: "strategy")), now: Self.t0.addingTimeInterval(3_600))
        #expect(bypass.hits.map(\.id) == plain.hits.map(\.id))
        #expect(bypass.crossEncoder?.status == .bypassed)
        #expect(bypass.crossEncoder?.requested == false)
        #expect(bypass.crossEncoder?.reason == "strategy")
        #expect(bypass.degradedStages == plain.degradedStages)
        #expect(bypass.request.rerankDirective == .bypass(reason: "strategy"))
    }

    // slow: the shared 200-row golden-input estate supplies the real 50-row pool and 30-row head before reranking and the caller's 20-row recut.
    @Test("apply reaches the scorer, reorders within the pool, re-cuts to the limit and reports applied")
    func apply() async throws {
        let (kit, handle) = try await openEstate(owner: "ce-apply")
        let plain = try await kit.recall(handle, request(directive: nil), now: Self.t0.addingTimeInterval(3_600))
        let wide = try await poolPage(kit, handle)
        #expect(wide.hits.count > 20)
        // Favour a candidate inside the head (incoming rank 6..30) so the
        // fusion can lift it above candidates it trailed.
        let favoredHit = try #require(wide.hits.dropFirst(5).first)
        let favoredIndexBefore = try #require(wide.hits.firstIndex { $0.id == favoredHit.id })
        let favored = try #require(favoredHit.drawer?.content.split(separator: " ").first { $0.hasPrefix("tag") }).description
        let log = ScoreLog()
        await kit.registerPairScorer(FakePairScorer(favored: favored, log: log, failing: false), for: handle)

        let applied = try await kit.recall(handle, request(directive: .apply(reason: "explicit")), now: Self.t0.addingTimeInterval(3_600))
        let report = try #require(applied.crossEncoder)
        #expect(report.status == .applied)
        #expect(report.requested)
        #expect(report.reason == "explicit")
        #expect(report.backend == "fake")
        #expect(report.profileID == CrossEncoderProfile.minilmL6.modelID)
        #expect(report.modelVersion == CrossEncoderProfile.minilmL6.modelVersion)
        #expect(report.pool == 50, "the pool is the manifest bound over the union of the lanes' winners")
        #expect(report.head == min(30, report.pool))
        #expect(report.spans == 3)
        #expect(report.scored == report.head)
        #expect(report.coldLoad == false)   // registered, not loaded
        #expect(report.stageMillis != nil)
        // The caller's limit and the original request come back.
        #expect(applied.hits.count == 20)
        #expect(applied.request.limit == 20)
        #expect(applied.degradedStages == plain.degradedStages)
        // The favoured candidate carries the best logit, so the crossRerank
        // formula leads with it.
        let favoredIndexAfter = try #require(applied.hits.firstIndex { $0.id == favoredHit.id })
        #expect(favoredIndexAfter == 0)
        #expect(favoredIndexAfter < favoredIndexBefore)
        // Every returned hit the classifier scored carries its logit as an
        // atomic column; the ranking score is the Ranker's, not a blend.
        let scoredHits = applied.hits.filter { !$0.score.cross.isNaN }
        #expect(!scoredHits.isEmpty)
        #expect(scoredHits.allSatisfy { abs($0.score.final - (1_000 + $0.score.cross)) < 1e-3 },
                "crossRerank scores a scored row as the offset plus its logit")
        // The scorer saw the query and at most head candidates × spans pairs.
        let calls = await log.calls
        #expect(calls.count == report.head)
        #expect(calls.allSatisfy { $0.query == "ledger reconciled clerk" && !$0.spans.isEmpty && $0.spans.count <= 3 })
        #expect(calls.contains { $0.spans.contains { $0.contains(favored) } })
    }
}

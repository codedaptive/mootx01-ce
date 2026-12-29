// RecallPlanEquivalenceTests.swift
//
// RECALL-PLAN-01 § 5 / § 9: the union-best recall (plan, fetch, compute,
// select) and its shared pool.
//   1. Three fixtures (the four-drawer estate with a span source and a
//      tunnel, the MMR-2 cross-port fixture, the cross-encoder stage estate
//      with its fake pair scorer) × every formula × `.matrixAware` and `.raw`
//      × `.full` and `.structured` × log off and on: a call served from the
//      per-handle fetch cache returns what a cold call returns: equal hits
//      (ids in order, explanations, bodies, span evidence, every score column
//      bit for bit), equal lane ranks, withheld counts, dense status,
//      degraded stages and cross report, and the served call reads no lane
//      and no pool.
//   2. With the log on, the two calls' log files are equal byte for byte.
//   3. Two techniques on one call: under the log, every technique's logged
//      rank equals the rank it logs when its own formula is the selected one,
//      ratings included.
//   4. Read counts: one body read per question at most, one batched engram
//      read, one payload batch per dense signal, no per-id vector or payload
//      read; a second call of the same question within the window reads no
//      lane and no pool; a capture in between makes it read again.
// Rust twin: tests/recall_plan_equivalence.rs.

import Testing
import Foundation
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

/// A query encoder with a fixed unit vector (dim 4).
private struct EquivalenceEncoder: SpanRerankEncoding {
    let modelID = "minilm-l6-v2-w60"
    func encodeQuery(_ text: String) async throws -> [Float] { [1, 0, 0, 0] }
}

/// Span rows for every id but every third (a row with no span stays not
/// scored), the cosine spread by the id's bytes so the span order is a real
/// order.
private struct EquivalenceSpans: SpanVectorReading {
    func spanVectors(itemIDs: [String], modelID: String) async throws -> [String: [SpanRerankVector]] {
        var rows: [String: [SpanRerankVector]] = [:]
        for id in itemIDs {
            let h = id.utf8.reduce(0) { ($0 &* 31 &+ Int($1)) & 0xFFFF }
            guard h % 3 != 0 else { continue }
            rows[id] = [SpanRerankVector(index: 0, int8: [Int8(20 + h % 100), 0, 0, 0], scale: 0.005,
                                         startWord: 0, endWord: 4)]
        }
        return rows
    }
}

/// A pair scorer that favours the spans carrying one token.
private struct EquivalencePairScorer: PairScorer {
    let profile: CrossEncoderProfile = .minilmL6
    let favored: String
    var backend: String { "fake" }
    func score(query: String, spans: [String]) async throws -> [Float] {
        spans.map { $0.contains(favored) ? 10 : Float($0.count % 7) - 3 }
    }
}

@Suite("RECALL-PLAN-01: the union-best recall and its shared pool", .serialized, .scratchDirectory)
struct RecallPlanEquivalenceTests {

    static let t0 = Date(timeIntervalSince1970: 1_700_000_000)

    struct Fixture {
        let name: String
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let query: String
        let limit: Int
    }

    private func newEstate(_ owner: String) async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: Self.t0)
        return (kit, try await kit.open(storage: storage, owner: credentials, now: Self.t0))
    }

    func frame(_ content: String, room: String) -> CaptureFrame {
        CaptureFrame(content: content, channel: .typed, room: room, latticeAnchor: .udc("000"),
                     addedBy: "equivalence-tests", embeddingModelID: "test-model-v1")
    }

    private func vectorStore() async throws -> VectorStore {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.migrate(to: VectorStore.schemaDeclaration)
        return VectorStore(storage: storage)
    }

    /// Four drawers (two with the query word, two in the vector store), a
    /// span source, and a tunnel from the first to the last drawer so the
    /// graph lane supplies a candidate.
    func fourDrawer() async throws -> Fixture {
        let (kit, handle) = try await newEstate("owner-eq-four")
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
        let store = try await vectorStore()
        let modelID = await corpus.modelID
        var ids: [String] = []
        for (i, content) in ["doc0 queryword alpha", "doc1 queryword beta beta beta beta",
                             "doc2 gamma delta", "doc3 epsilon zeta"].enumerated() {
            let drawer = try await kit.capture(handle, frame(content, room: "eq-room"), now: Self.t0.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            if i % 2 == 0 {
                try await store.addVector(itemID: drawer.id, engram: try await corpus.embed(content),
                                          modelID: modelID, modelVersion: "1.0", filedAt: Self.t0)
            }
            ids.append(drawer.id)
        }
        let estate = try await kit.estate(for: handle)
        _ = try await estate.capture(TunnelCaptureFrame(
            sourceWing: "eq-room", sourceRoom: "eq-room", targetWing: "eq-room", targetRoom: "eq-room",
            label: "eq-link", addedBy: "equivalence-tests", sourceDrawerId: ids[0], targetDrawerId: ids[3],
            kind: .references), now: Self.t0.addingTimeInterval(4))
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(store, for: handle)
        await kit.registerSpanRerank(EquivalenceEncoder(), spanVectors: EquivalenceSpans(), for: handle)
        return Fixture(name: "four-drawer", kit: kit, handle: handle, query: "queryword", limit: 3)
    }

    private struct MMRFixture: Decodable {
        let query: String
        let limit: Int
        let bodies: [String]
    }

    /// The MMR-2 cross-port fixture: near-duplicates of the query and diverse
    /// bodies, every body in the corpus and the vector store.
    func mmr() async throws -> Fixture {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance").appendingPathComponent("union_best_mmr_fixture.json")
        let fixture = try JSONDecoder().decode(MMRFixture.self, from: try Data(contentsOf: url))
        let (kit, handle) = try await newEstate("owner-eq-mmr")
        let corpus = try await attachedCorpus(kit, handle)
        let store = try await vectorStore()
        let modelID = await corpus.modelID
        for (i, body) in fixture.bodies.enumerated() {
            let drawer = try await kit.capture(handle, frame(body, room: "eq-mmr"), now: Self.t0.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            try await store.addVector(itemID: drawer.id, engram: try await corpus.embed(body), modelID: modelID,
                                      modelVersion: "1.0", filedAt: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(store, for: handle)
        return Fixture(name: "mmr-2", kit: kit, handle: handle, query: fixture.query, limit: fixture.limit)
    }

    /// The cross-encoder stage estate: 200 drawers, every fourth with the
    /// query terms, a fake pair scorer favouring one drawer's tag.
    func crossStage() async throws -> Fixture {
        let (kit, handle) = try await newEstate("owner-eq-cross")
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
        for i in 0..<200 {
            let padding = (0..<(i % 9 + 1)).map { "filler\($0 + i)" }.joined(separator: " ")
            let content = i % 4 == 0
                ? "ledger note tag\(i)zz \(padding) reconciled by clerk \(i % 13)"
                : "invoice archive tag\(i)zz \(padding) filed by assistant \(i % 11)"
            let drawer = try await kit.capture(handle, frame(content, room: "eq-cross"), now: Self.t0.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerPairScorer(EquivalencePairScorer(favored: "tag36zz"), for: handle)
        return Fixture(name: "cross-stage", kit: kit, handle: handle, query: "ledger reconciled clerk", limit: 10)
    }

    func request(_ fixture: Fixture, scoring: GLKRecallScoring, hydration: HydrationLevel,
                         formula: RecallFormula, door: String? = nil) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [.unconfirmed], hydrationLevel: hydration, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: scoring, limit: fixture.limit, fallback: .allowDegraded,
            queryText: fixture.query, origin: .internal, recallShape: RecallShape(formula: formula.rawValue),
            door: door)
    }

    /// Every float of a score vector as its bit pattern, so NaN compares equal
    /// to NaN and a one-ulp drift fails.
    private func bits(_ v: RecallScoreVector) -> [UInt32] {
        [v.locus, v.bm25, v.vector, v.fieldFit, v.coOccurrence, v.temporal, v.graph, v.preference,
         v.redundancyPenalty, v.final, v.dense, v.span, v.cross].map(\.bitPattern) + [UInt32(bitPattern: Int32(v.hammingDistance))]
    }

    private func expectSame(_ a: GLKRecallResult, _ b: GLKRecallResult, _ label: String) {
        #expect(a.hits.map(\.id) == b.hits.map(\.id), "\(label): ids in order")
        #expect(a.hits.map(\.explanation) == b.hits.map(\.explanation), "\(label): explanations")
        #expect(a.hits.map { $0.drawer?.content } == b.hits.map { $0.drawer?.content }, "\(label): bodies")
        #expect(a.hits.map(\.spanHit) == b.hits.map(\.spanHit), "\(label): span evidence")
        #expect(a.hits.map { bits($0.score) } == b.hits.map { bits($0.score) }, "\(label): score columns")
        #expect(a.laneRanks == b.laneRanks, "\(label): lane ranks")
        #expect(a.withheldBySensitivity == b.withheldBySensitivity, "\(label): withheld")
        #expect(a.denseLaneStatus == b.denseLaneStatus, "\(label): dense status")
        #expect(a.degradedStages == b.degradedStages, "\(label): degraded stages")
        // The cross report's `ms=` token is the stage's wall-clock time, which
        // two runs never share; every other token must agree.
        func untimed(_ line: String?) -> [Substring]? {
            line.map { $0.split(separator: " ").filter { !$0.hasPrefix("ms=") } }
        }
        #expect(untimed(a.crossEncoder?.summaryLine) == untimed(b.crossEncoder?.summaryLine), "\(label): cross report")
        #expect(a.unionProfile.map { [$0.locusSharpness, $0.bm25Sharpness, $0.vectorSharpness, $0.signalAgreement,
                                     $0.redundancy, $0.matrixCoherence].map(\.bitPattern) }
                == b.unionProfile.map { [$0.locusSharpness, $0.bm25Sharpness, $0.vectorSharpness, $0.signalAgreement,
                                         $0.redundancy, $0.matrixCoherence].map(\.bitPattern) },
                "\(label): union profile")
    }

    func logPath(_ tag: String) -> String {
        TestScratch.directory.appendingPathComponent("eq-\(tag)-\(UUID().uuidString).jsonl").path
    }

    /// One request twice: a cold call (the generation bumped, so the fetch
    /// cache misses) and the same request served from the cache. With the
    /// log on, each call writes its own file and the two are compared byte
    /// for byte. Returns the two calls' read counts.
    @discardableResult
    func compare(_ fixture: Fixture, _ request: GLKRecallRequest, log: Bool, label: String) async throws
        -> (cold: RecallReadCounts?, served: RecallReadCounts?) {
        let kit = fixture.kit, handle = fixture.handle
        let coldLog = logPath("cold"), servedLog = logPath("served")
        await kit.bumpRecallGeneration(handle)
        #if MOOTX01_DEVELOPER
        if log { await kit.configureSignalLog(coldLog, runID: "eq", for: handle) }
        #endif
        let cold = try await kit.recall(handle, request, now: Self.t0.addingTimeInterval(1_000))
        let coldReads = await kit.lastRecallReadCounts[handle]
        #if MOOTX01_DEVELOPER
        if log { await kit.configureSignalLog(servedLog, runID: "eq", for: handle) }
        #endif
        let served = try await kit.recall(handle, request, now: Self.t0.addingTimeInterval(1_000))
        let servedReads = await kit.lastRecallReadCounts[handle]
        #if MOOTX01_DEVELOPER
        if log { await kit.configureSignalLog(nil, for: handle) }
        #endif
        expectSame(cold, served, label)
        #expect(servedReads?.poolLoads == 0 && servedReads?.lexicalReads == 0,
                "\(label): the second call is served from the cache (got \(String(describing: servedReads)))")
        #if MOOTX01_DEVELOPER
        if log {
            let a = try String(contentsOfFile: coldLog, encoding: .utf8)
            let b = try String(contentsOfFile: servedLog, encoding: .utf8)
            #expect(!a.isEmpty && a == b, "\(label): the two logs are equal byte for byte")
        }
        #endif
        return (coldReads, servedReads)
    }
}

// RecallFetchTests.swift
//
// The FETCH stage of the union-best recall (RECALL-PLAN-01 § 3): the read
// counts the fetch records at its read sites against the read-count
// contract, on the four-drawer fixture with a corpus, a vector store and a
// span source. Every count is taken at the call site of the read it names
// (`RecallReadCounts`): LocusKit and SynapseKit hand GeniusLocusKit concrete
// actors with no seam to wrap, so the count lives where GLK makes the call.
// Rust twin: tests/recall_fetch_tests.rs.

import Testing
import Foundation
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("RecallFetch: one read per signal")
struct RecallFetchTests {

    private static let t0 = Date(timeIntervalSince1970: 1_700_000_000)

    /// A query encoder with a fixed unit vector, so the span rows decide the
    /// span cosines.
    private struct FixedEncoder: SpanRerankEncoding {
        let modelID = "minilm-l6-v2-w60"
        func encodeQuery(_ text: String) async throws -> [Float] { [1, 0, 0, 0] }
    }

    /// One span row for every requested id.
    private struct EveryRowSpans: SpanVectorReading {
        func spanVectors(itemIDs: [String], modelID: String) async throws -> [String: [SpanRerankVector]] {
            Dictionary(uniqueKeysWithValues: itemIDs.map {
                ($0, [SpanRerankVector(index: 0, int8: [100, 0, 0, 0], scale: 0.005, startWord: 0, endWord: 4)])
            })
        }
    }

    /// Four drawers: two carry the query word, two are in the vector store,
    /// all four in the corpus; a span source answers every id.
    private func openEstate(owner: String) async throws -> (GeniusLocusKit, EstateHandle, [String]) {
        let kit = GeniusLocusKit()
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: credentials, now: Self.t0)
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
        let vsStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let modelID = await corpus.modelID
        var ids: [String] = []
        for (i, content) in ["doc0 queryword alpha", "doc1 queryword beta beta", "doc2 gamma delta", "doc3 epsilon"].enumerated() {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "fetch-room", latticeAnchor: .udc("000"),
                addedBy: "fetch-tests", embeddingModelID: "test-model-v1"), now: Self.t0.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            if i % 2 == 0 {
                try await vectorStore.addVector(
                    itemID: drawer.id, engram: try await corpus.embed(content), modelID: modelID,
                    modelVersion: "1.0", filedAt: Self.t0)
            }
            ids.append(drawer.id)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)
        await kit.registerSpanRerank(FixedEncoder(), spanVectors: EveryRowSpans(), for: handle)
        return (kit, handle, ids)
    }

    private func request(_ query: String?, hydration: HydrationLevel, chain: [LocusKit.Filter] = [.unconfirmed],
                         scoring: GLKRecallScoring = .raw) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: chain, hydrationLevel: hydration, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: scoring, limit: 10, fallback: .allowDegraded,
            queryText: query, origin: .internal)
    }

    /// Plan and fetch `request` the way the director does.
    private func fetch(_ kit: GeniusLocusKit, _ handle: EstateHandle, _ request: GLKRecallRequest) async throws -> RecallFetched {
        try await kit.planAndFetchUnionBest(
            handle, request, frontierK: 64, bm25ListCap: 64, now: Date(timeIntervalSince1970: 1_800_000_000)).fetched
    }

    @Test("a question under a .full frame: one pool load carries every body; no per-id read; no frame scan")
    func fullFrameQuestionReadsOncePerSignal() async throws {
        let (kit, handle, _) = try await openEstate(owner: "fetch-full")
        let f = try await fetch(kit, handle, request("queryword", hydration: .full, scoring: .matrixAware))
        let r = f.reads
        #expect(r.frameScans == 0, "a question proposes nothing from the frame scan and names no scope")
        #expect(r.lexicalReads == 1)
        #expect(r.poolLoads == 1)
        #expect(r.bodyReads == 0, "the .full pool load is the body read")
        #expect(f.bodyByID.count == f.drawerIndex.count && !f.drawerIndex.isEmpty)
        #expect(r.perIDVectorReads == 0 && r.perIDPayloadReads == 0)
        #expect(r.engramBatchReads <= 1, "one batched engram read for the rows the Hamming lane did not list")
        #expect(r.denseFillCalls <= 1 && r.denseFillSignalBatches == r.denseFillCalls,
                "one payload batch per dense signal (one signal here)")
        #expect(r.queryEmbeddings == 1 && r.denseNearestReads == 1, "the query is embedded once for both dense reads")
        #expect(r.tieContentLoads <= 1)
        #expect(r.spanQueryEncodes == 1 && r.spanRowReads == 1, "matrixAware fills span: one encode, one row read")
        #expect(r.ratingReads == 1, "the matrixAware default formula is weighted: one ratings read")
        #expect(f.locusSlice.isEmpty && !f.scanRan)
    }

    @Test("a question under a .structured frame: the pool is body-free; raw scoring reads no span and no ratings")
    func structuredFrameQuestionReadsNoBodies() async throws {
        let (kit, handle, _) = try await openEstate(owner: "fetch-structured")
        let f = try await fetch(kit, handle, request("queryword", hydration: .structured))
        #expect(f.reads.poolLoads == 1 && f.reads.bodyReads == 0)
        #expect(f.bodyByID.isEmpty, "a .structured pool carries no body")
        #expect(f.reads.spanRowReads == 0 && f.reads.spanQueryEncodes == 0, "raw reads no span column")
        #expect(f.reads.ratingReads == 0, "raw reads no ratings")
    }

    @Test("no question: the frame scan proposes, no query lane reads")
    func noQuestionScansTheFrame() async throws {
        let (kit, handle, ids) = try await openEstate(owner: "fetch-browse")
        let f = try await fetch(kit, handle, request(nil, hydration: .structured))
        #expect(f.reads.frameScans == 1)
        #expect(f.reads.lexicalReads == 0 && f.reads.binaryNearestReads == 0 && f.reads.denseNearestReads == 0)
        #expect(Set(f.locusSlice.map(\.id)) == Set(ids))
        #expect(f.scanRan)
    }

    @Test("a question with a named scope scans the frame for the scope and proposes nothing from it")
    func namedScopeScansWithoutProposing() async throws {
        let (kit, handle, _) = try await openEstate(owner: "fetch-scope")
        let f = try await fetch(kit, handle, request("queryword", hydration: .structured,
                                                     chain: [.unconfirmed, .inWing("Agentic Memory")]))
        #expect(f.reads.frameScans == 1)
        #expect(f.scanRan && f.locusSlice.isEmpty, "the scope's rows are read; the locus lane supplies none")
        #expect(f.laneRanks.values.allSatisfy { $0["locus"] == nil }, "no locus rank under a question")
    }
}

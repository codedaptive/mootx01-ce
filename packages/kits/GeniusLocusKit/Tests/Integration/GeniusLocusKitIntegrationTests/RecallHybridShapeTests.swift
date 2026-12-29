// RecallHybridShapeTests.swift
//
// Pins for the lane columns a hybrid or corpusOnly hit carries, and for the
// lane roster of the hybrid path. Parity peer of Rust
// recall_hybrid_shape_parity.rs; the two files pin the same values.
//
// Contract (GENIUSLOCUSKIT_SPEC 3.5.0): under every scoring, a hit returned by
// Hybrid or CorpusOnly recall carries PER-SIGNAL lane columns. `locus` is the
// locus ramp `(frontierK - rank) / frontierK` when the locus lane supplied the
// hit, `bm25` is the BM25 score when the BM25 lane supplied it, `vector` is the
// Hamming similarity `(256 - distance) / 256` when the vector lane supplied it,
// and each column is 0 where its lane did not supply the hit. `final` is the
// fused or merged score and the ranking reads `final` alone. The hybrid path
// fuses the locus, BM25 and vector lanes and no other: a drawer only a tunnel
// would reach is not a hybrid candidate.
//
// Tests:
//  1. hybridRrfHitsCarryPerSignalColumns: four drawers, two with the query
//     word, two in the vector store. Under hybrid `.rrf` the hit every lane
//     supplied, the hits two lanes supplied and the locus-only hit each carry
//     their lanes' own scores and 0 elsewhere.
//  2. hybridRawHitsCarryPerSignalColumns: the same estate under `.raw`.
//  3. corpusOnlyRrfHitsCarryPerSignalColumns: the same estate under corpusOnly
//     `.rrf`: `locus` is 0 on every hit, the BM25-only and vector-only hits
//     carry one column, the locus-only drawer is absent.
//  4. hybridRrfDoesNotSupplyGraphOnlyCandidates: a drawer outside the locus
//     frontier reached only by a tunnel from the newest drawer is absent from
//     hybrid `.rrf` hits and lane ranks; the unionBest graph lane reaches it
//     (control), so the fixture is real.
//
// Tests 1 to 4 live in RecallHybridShapeTests+LaneColumns.swift; the hybrid
// `.raw` signal-log tests in RecallHybridShapeTests+SignalLog.swift.

import Testing
import Foundation
import LocusKit
import CorpusKit
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("Recall hybrid and corpusOnly hit columns are per-signal; hybrid has no graph lane", .scratchDirectory)
struct RecallHybridShapeTests {

    static let t0 = Date(timeIntervalSince1970: 1_700_000_000)
    /// `min(max(limit * 4, 64), 256)` for every limit at or below 16.
    static let frontierK = 64

    // MARK: - Estate factory

    func openEstate(owner ownerID: String) async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: ownerID)
        let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
        let storage = InMemoryStorage(configuration: config)
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.t0)
        return (kit, handle)
    }

    func captureDrawer(content: String, kit: GeniusLocusKit, handle: EstateHandle, now: Date = Self.t0) async throws -> Drawer {
        let frame = CaptureFrame(
            content: content,
            channel: .typed,
            room: "shape-room",
            latticeAnchor: .udc("000"),
            addedBy: "shape-tests",
            embeddingModelID: "test-model-v1"
        )
        return try await kit.capture(handle, frame, now: now)
    }

    /// Recall frame matching every currently-believed row.
    private func activeFrame() -> RecallFrame {
        RecallFrame(
            filterChain: [.unconfirmed],
            hydrationLevel: .structured,
            ordering: .byEventTimeDesc
        )
    }

    func request(mode: GLKRecallMode, scoring: GLKRecallScoring, limit: Int, query: String?) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: activeFrame(),
            mode: mode,
            scoring: scoring,
            limit: limit,
            fallback: .allowDegraded,
            queryText: query,
            origin: .internal
        )
    }

    /// The locus ramp for a zero-based rank at the default frontier.
    private func ramp(_ rank: Int) -> Float {
        Float(Self.frontierK - rank) / Float(Self.frontierK)
    }

    /// A bag-of-tokens direction: every token adds a cosine ridge keyed on
    /// its id, so two texts that share a token share part of their direction
    /// and the Hamming lane ranks the text sharing the query word nearer than
    /// one that shares none. The same closure as the Rust twin's `MiniLM`
    /// inference. (A direction that varies in two dimensions alone never
    /// flips a +-1 SimHash plane, so token count alone cannot separate
    /// drawers.)
    func makeCorpus(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> CorpusContentEngine {
        try await attachedCorpus(kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
    }

    private func makeVectorStore() async throws -> VectorStore {
        let vsStorage = InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        return VectorStore(storage: vsStorage)
    }

    /// The lane oracles for the four-drawer estate, read from the corpus and
    /// the vector store directly so the pins do not depend on the director.
    struct LaneOracle {
        /// BM25 score by drawer id for the query, from `bm25TopKBySource`.
        let bm25: [String: Float]
        /// Hamming similarity `(256 - distance) / 256` by drawer id for the
        /// query engram, from `findNearest`.
        let vector: [String: Float]
    }

    /// Four drawers, oldest first:
    ///   ids[0] "doc0 queryword alpha": query word, in the vector store (three lanes)
    ///   ids[1] "doc1 queryword beta beta beta beta": query word, not in the store
    ///          (locus + BM25); longer, so BM25 ranks it below ids[0]
    ///   ids[2] "doc2 gamma delta":     no query word, in the store (locus + vector);
    ///          it shares no token with the query, so it sits further from the
    ///          query than ids[0], which shares the query word
    ///   ids[3] "doc3 epsilon zeta":    no query word, not in the store (locus only)
    /// The locus lane ranks newest first, so ids[3] has locus rank 0. No lane
    /// holds a tie, so every rank the RRF pins read is fixed.
    func openFourDrawerEstate() async throws -> (kit: GeniusLocusKit, handle: EstateHandle, ids: [String], query: String, oracle: LaneOracle) {
        let (kit, handle) = try await openEstate(owner: "owner-shape-four")
        let corpus = try await makeCorpus(kit, handle)
        let vectorStore = try await makeVectorStore()
        let hammingModelID = await corpus.modelID
        let query = "queryword"
        let contents = ["doc0 queryword alpha", "doc1 queryword beta beta beta beta", "doc2 gamma delta", "doc3 epsilon zeta"]
        let inStore: Set<Int> = [0, 2]
        var ids: [String] = []
        for (i, content) in contents.enumerated() {
            let drawer = try await captureDrawer(content: content, kit: kit, handle: handle, now: Self.t0.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            if inStore.contains(i) {
                let engram = try await corpus.embed(content)
                try await vectorStore.addVector(
                    itemID: drawer.id, engram: engram, modelID: hammingModelID,
                    modelVersion: "1.0", filedAt: Self.t0)
            }
            ids.append(drawer.id)
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)

        var bm25: [String: Float] = [:]
        for hit in try await corpus.bm25TopKBySource(query: query, limit: Self.frontierK) {
            bm25[hit.sourceID] = hit.score
        }
        var vector: [String: Float] = [:]
        let probe = try await corpus.embed(query)
        for m in try await vectorStore.findNearest(probe: probe, modelID: hammingModelID, limit: Self.frontierK) {
            vector[m.itemID] = Float(256 - m.distance) / 256.0
        }
        #expect(Set(bm25.keys) == Set([ids[0], ids[1]]), "BM25 matches the two query-word drawers (got \(bm25.keys))")
        #expect(Set(vector.keys) == Set([ids[0], ids[2]]), "the vector store holds two drawers (got \(vector.keys))")
        #expect((bm25[ids[0]] ?? 0) > (bm25[ids[1]] ?? 0), "the shorter query-word drawer leads BM25 (no tie): \(bm25)")
        #expect((vector[ids[0]] ?? 0) > (vector[ids[2]] ?? 0), "the drawer sharing the query word is nearer the query (no tie): \(vector)")
        return (kit, handle, ids, query, LaneOracle(bm25: bm25, vector: vector))
    }

    /// The columns a hybrid hit for `id` must carry under a question: locus 0
    /// (the locus lane supplies nothing and casts no vote),
    /// the BM25 oracle or 0, the Hamming oracle or 0.
    func expectHybridColumns(_ hit: RecallHit, oracle: LaneOracle, label: String) {
        let wantBm25 = oracle.bm25[hit.id] ?? 0
        let wantVector = oracle.vector[hit.id] ?? 0
        #expect(hit.score.locus == 0, "\(label): no locus ramp under a question, got \(hit.score.locus)")
        #expect(abs(hit.score.bm25 - wantBm25) < 1e-6,
                "\(label): bm25 is the BM25 lane score \(wantBm25), got \(hit.score.bm25)")
        #expect(abs(hit.score.vector - wantVector) < 1e-6,
                "\(label): vector is the Hamming similarity \(wantVector), got \(hit.score.vector)")
        #expect(!hit.sources.contains(.locusBitmap), "\(label): the locus lane supplied nothing under a question")
        #expect(hit.sources.contains(.corpusBM25) == (wantBm25 > 0), "\(label): BM25 provenance matches the column")
        #expect(hit.sources.contains(.vectorHamming) == (wantVector > 0), "\(label): vector provenance matches the column")
        #expect(!hit.sources.contains(.locusGraph), "\(label): hybrid has no graph lane")
    }
}

// ScopedSemanticLanesTests.swift
//
// Scope-first semantic lanes (GENIUSLOCUSKIT_SPEC 4.65.0, lanes 3 and 5):
// under a named scope the unionBest Hamming lane and the dense lane rank only
// the scope's drawers and take their top-k from those, so a wing- or
// id-scoped recall is not starved by an estate-wide head that lies in other
// wings. Unscoped recalls read exactly as before.
//
// The fixture: 300 "near" drawers in wing "near" that all but repeat the
// question, and 80 "far" drawers in wing "far" (the scope) that share fewer
// of its words. At frontierK 64 the estate-wide Hamming over-fetch (256) and
// the dense top 64 are all near drawers, so a recall scoped to "far" that
// filtered the estate-wide lists after the cut had no semantic candidate.
// Rust twin: tests/scoped_semantic_lanes_tests.rs.

import Testing
import Foundation
import LocusKit
import CorpusKit
import EngramLib
@testable import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("Scope-first semantic lanes", .serialized)
struct ScopedSemanticLanesTests {

    private static let t0 = Date(timeIntervalSince1970: 1_700_000_000)
    private static let query = "orchard lantern harbor meadow"
    private static let frontierK = 64
    /// Words the far drawers draw from; some carry query words, most do not.
    private static let farWords = ["orchard", "pebble", "lantern", "violet", "copper", "harbor",
                                   "thistle", "meadow", "quartz", "willow", "saffron"]

    private struct Fixture {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let corpus: CorpusContentEngine
        let contentByID: [String: String]
        let farIDs: Set<String>
    }

    private static func farContent(_ i: Int) -> String {
        "far \(i) \(farWords[i % 11]) \(farWords[(i * 3 + 1) % 11]) \(farWords[(i * 7 + 2) % 11])"
    }

    private func openFixture(owner: String) async throws -> Fixture {
        let kit = GeniusLocusKit()
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: credentials, now: Self.t0)
        let corpus = try await attachedCorpus(
            kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
        let vsStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vsStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectorStore = VectorStore(storage: vsStorage)
        let modelID = await corpus.modelID
        var contentByID: [String: String] = [:]
        var farIDs: Set<String> = []
        let rows: [(content: String, wing: String)] =
            (0..<300).map { (content: "\(Self.query) near \($0)", wing: "near") }
            + (0..<80).map { (content: Self.farContent($0), wing: "far") }
        for row in rows {
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: row.content, channel: .typed, room: "\(row.wing)-room", latticeAnchor: .udc("000"),
                addedBy: "scoped-lane-tests", embeddingModelID: "test-model-v1", wing: row.wing), now: Self.t0.addingTimeInterval(TimeInterval(contentByID.count)))
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            try await vectorStore.addVector(
                itemID: drawer.id, engram: try await corpus.embed(row.content), modelID: modelID,
                modelVersion: "1.0", filedAt: Self.t0)
            contentByID[drawer.id] = row.content
            if row.wing == "far" { farIDs.insert(drawer.id) }
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectorStore, for: handle)
        return Fixture(kit: kit, handle: handle, corpus: corpus, contentByID: contentByID, farIDs: farIDs)
    }

    private func request(_ chain: [LocusKit.Filter]) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: chain, hydrationLevel: .structured, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .raw, limit: 10, fallback: .allowDegraded,
            queryText: Self.query, origin: .internal)
    }

    private func fetch(_ fx: Fixture, _ chain: [LocusKit.Filter]) async throws -> RecallFetched {
        // The BM25 list cap at the default (low) effort level is frontierK.
        try await fx.kit.planAndFetchUnionBest(fx.handle, request(chain), frontierK: Self.frontierK,
                                           bm25ListCap: Self.frontierK, now: Date(timeIntervalSince1970: 1_800_000_000)).fetched
    }

    // slow: the 300 near and 80 far bodies keep the scoped top-64 oracle comparable to the recorded unscoped fixture.
    @Test("a wing-scoped recall's Hamming and dense candidates are all in scope and are the scope's true top-k")
    func scopedLanesRankTheScope() async throws {
        let fx = try await openFixture(owner: "scoped-lanes")
        let f = try await fetch(fx, [.unconfirmed, .inWing("far")])
        #expect(f.degradedStages.isEmpty, "no lane degraded: \(f.degradedStages)")

        // Hamming lane: the scope's brute-force order (similarity, then the
        // content tie-break the lane applies), cut at frontierK. The scope is
        // 80 rows, inside the 4x over-fetch, so the over-fetch cuts nothing.
        let probe = try #require(f.sketch.queryEngram)
        var hammingTruth: [(id: String, sim: Float)] = []
        for id in fx.farIDs {
            let stored = try await fx.corpus.embed(fx.contentByID[id]!)
            hammingTruth.append((id, Float(256 - EngramLib.distance(probe, stored)) / 256.0))
        }
        hammingTruth.sort { a, b in
            if a.sim != b.sim { return a.sim > b.sim }
            return fx.contentByID[a.id]! < fx.contentByID[b.id]!
        }
        #expect(!f.vectorHits.isEmpty, "the scoped Hamming lane proposes")
        #expect(f.vectorHits.allSatisfy { fx.farIDs.contains($0.id) }, "every Hamming candidate is in scope")
        #expect(f.vectorHits.map(\.id) == hammingTruth.prefix(Self.frontierK).map(\.id),
                "the Hamming list is the scope's top-k in order")
        #expect(f.vectorHits.map(\.score.vector) == hammingTruth.prefix(Self.frontierK).map(\.sim))

        // Dense lane: the scope's brute-force top-k by the stored rows'
        // similarity (ties by id), the same values the back-fill reads.
        let sims = await fx.corpus.floatSimilarityPerSignal(
            queryVectors: f.queryEmbeddings, contentIDs: fx.farIDs.sorted())
        let signal = try #require(sims.first)
        let denseTruth = signal.similarities.sorted { a, b in
            if a.value != b.value { return a.value > b.value }
            return a.key < b.key
        }.prefix(Self.frontierK).map(\.key)
        #expect(!f.denseHits.isEmpty, "the scoped dense lane proposes")
        #expect(f.denseHits.allSatisfy { fx.farIDs.contains($0.id) }, "every dense candidate is in scope")
        #expect(Set(f.denseHits.map(\.id)) == Set(denseTruth), "the dense list is the scope's top-k")
        #expect(f.denseHits.count == min(Self.frontierK, signal.similarities.count))
        let unscoped = try await fetch(fx, [.unconfirmed])
        #expect(f.reads.binaryNearestReads == unscoped.reads.binaryNearestReads
                && f.reads.denseNearestReads == unscoped.reads.denseNearestReads,
                "the scope changes what each lane reads, not how many reads it makes")
    }

    // slow: the recorded 380-body corpus must starve an after-the-cut filter while its 80-row far scope still fills top-64.
    @Test("the estate-wide head does not hold the scope's k: the fixture starves an after-the-cut filter")
    func theEstateHeadDoesNotHoldTheScopesK() async throws {
        let fx = try await openFixture(owner: "scoped-lanes-head")
        let f = try await fetch(fx, [.unconfirmed])
        #expect(f.vectorHits.count == Self.frontierK && f.denseHits.count == Self.frontierK)
        let farHamming = f.vectorHits.filter { fx.farIDs.contains($0.id) }.count
        let farDense = f.denseHits.filter { fx.farIDs.contains($0.id) }.count
        #expect(farHamming < Self.frontierK && farDense < Self.frontierK,
                "the unscoped heads hold \(farHamming) / \(farDense) far drawers: a filter after the cut cannot fill the scope's k")
    }

    // slow: all 380 bodies contribute to the pinned Hamming/dense lane counts and digest; pruning bodies changes the oracle.
    @Test("an unscoped recall's lanes are unchanged, against the recorded fixture")
    func unscopedLanesMatchTheRecordedFixture() async throws {
        let fx = try await openFixture(owner: "scoped-lanes-unscoped")
        let f = try await fetch(fx, [.unconfirmed])
        let digest = Self.laneDigest(f, contentByID: fx.contentByID)
        #expect(f.vectorHits.count == Self.recordedUnscoped.hamming && f.denseHits.count == Self.recordedUnscoped.dense,
                "unscoped lane rows \(f.vectorHits.count) / \(f.denseHits.count)")
        #expect(digest == Self.recordedUnscoped.digest, "unscoped lane digest \(digest)")
    }

    @Test("scopedBinaryNearest is the brute-force top-k of the payloads it is given, ties by item id")
    func scopedBinaryNearestIsBruteForce() throws {
        let fixture = Self.binaryVector()
        let got = GeniusLocusKit.scopedBinaryNearest(
            probe: fixture.probe, payloads: fixture.payloads, modelID: "m", metric: .binary(.hamming), limit: 5)
        #expect(got.map(\.itemID) == Self.binaryVectorExpected)
        #expect(got.map(\.distance) == [0, 1, 1, 2, 2])
        let jaccard = GeniusLocusKit.scopedBinaryNearest(
            probe: fixture.probe, payloads: fixture.payloads, modelID: "m", metric: .binary(.jaccard), limit: 3)
        let truth = fixture.payloads.compactMap { id, payload -> (String, Double)? in
            guard let e = try? payload.asEngram() else { return nil }
            return (id, EngramLib.jaccardSimilarities(probe: fixture.probe, candidates: [e])[0])
        }.sorted { a, b in Float(a.1) != Float(b.1) ? Float(a.1) > Float(b.1) : a.0 < b.0 }
        #expect(jaccard.map(\.itemID) == truth.prefix(3).map(\.0))
        #expect(jaccard.map { $0.score.map(Float.init) } == truth.prefix(3).map { Float($0.1) })
        #expect(GeniusLocusKit.scopedBinaryNearest(
            probe: fixture.probe, payloads: fixture.payloads, modelID: "m", metric: .binary(.hamming), limit: 0).isEmpty)
    }

    // MARK: - Fixtures

    /// The cross-port binary vector: a probe with the low 64 bits set, eight
    /// stored engrams at Hamming distances 0, 1, 1, 2, 2, 3, 3, 4 from it
    /// (bits cleared from the low word), keyed so the ties sort by id.
    /// Rust twin: `scoped_binary_nearest_is_brute_force`.
    private static func binaryVector() -> (probe: Engram, payloads: [String: VectorPayload]) {
        let probe = Engram(block0: UInt64.max, block1: 0, block2: 0, block3: 0)
        let cleared: [(id: String, bits: UInt64)] = [
            ("e", 0), ("d", 0b1), ("b", 0b10), ("h", 0b11), ("a", 0b101), ("g", 0b111), ("c", 0b1011), ("f", 0b1111)]
        var payloads: [String: VectorPayload] = [:]
        for entry in cleared {
            payloads[entry.id] = VectorPayload(engram: Engram(block0: UInt64.max ^ entry.bits, block1: 0, block2: 0, block3: 0))
        }
        payloads["z-float"] = VectorPayload(floats: [0.5, 0.5])
        return (probe, payloads)
    }
    /// Distances: e 0; b 1, d 1; a 2, h 2 → e, b, d, a, h.
    private static let binaryVectorExpected = ["e", "b", "d", "a", "h"]

    /// FNV-1a 64 over the lanes' rows in order, `lane \t content \t score`
    /// with the score at six decimals: the unscoped lanes' content order and
    /// values, independent of the drawer ids a capture mints. Each lane's
    /// last score class (the rows tied with its last row) is left out: which
    /// of the tied rows survive a cut is decided by drawer id (the indexes'
    /// id tie-break), and the ids are minted fresh by every capture, so that
    /// class alone is not reproducible between runs.
    private static func laneDigest(_ f: RecallFetched, contentByID: [String: String]) -> String {
        var lines: [String] = []
        for (lane, hits) in [("hamming", f.vectorHits), ("dense", f.denseHits)] {
            let floor = hits.last?.score.final ?? -Float.greatestFiniteMagnitude
            for hit in hits where hit.score.final > floor {
                lines.append("\(lane)\t\(contentByID[hit.id] ?? hit.id)\t\(String(format: "%.6f", hit.score.final))")
            }
        }
        var hash: UInt64 = 14_695_981_039_346_656_037
        for byte in lines.joined(separator: "\n").utf8 { hash = (hash ^ UInt64(byte)) &* 1_099_511_628_211 }
        return String(format: "%016llx", hash)
    }

    /// Recorded from the unscoped fetch before the scope-first change
    /// (base 0fa256fbb): the Hamming and dense row counts and the lane digest.
    private static let recordedUnscoped: (hamming: Int, dense: Int, digest: String) = (64, 64, "ef09abf7316bc135")
}

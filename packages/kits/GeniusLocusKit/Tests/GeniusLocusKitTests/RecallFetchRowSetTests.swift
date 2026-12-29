// RecallFetchRowSetTests.swift
//
// The union-best fetch's row set: the structural fingerprint lane merged by
// id, the graph lane ranked on the neighbours the frame admits, and a merged
// buffer that drops no row (the pool is every lane's proposals before the
// caps, GENIUSLOCUSKIT_SPEC § Pool ceiling).
//
// - A row both Hamming lanes list (Lane A, the corpus engram; Lane B, the
//   structural fingerprint) takes one place in the Hamming list at the higher
//   of its two scores, in both ports.
// - A frame-excluded tunnel neighbour holds no `graph` rank. The admitted
//   neighbours are ranked in discovery order (anchor order, each anchor's
//   tunnels in filed order), not the frame's order, in both ports.
// - The merged buffer holds every row of the five lane lists: a graph lane of
//   512 neighbours beside full lexical and Hamming lanes drops none.
// - The cross-port fixture Tests/Conformance/recall_fetch_row_set_fixture.txt
//   pins the Hamming list, the graph ranks, the BM25 cut, the pool rows, the
//   scored set, the hits' lane ranks and the report for both candidate picks
//   at low and high, and the Hamming list under a Jaccard Shape (both lanes
//   read the Shape's binary metric).
//
// The fixture estate is id-free (capture mints ids at random). The corpus's
// one model gives every text the engram `rowSetProbe`, so the Lane A probe is
// `rowSetProbe`; the Lane B probe is the query's structural fingerprint (the
// query names one entity, `Reconciled`). Each vector row is stored as its
// lane's probe with the first `d` bits flipped, so its distance is exactly
// `d`. The merged Hamming list's distances are distinct (each transcript
// asserts its scores are), and every row's content carries its `tag<i>zz`
// token, so the content tie-break is id-free too. Thirteen rows, nine
// admissible pool rows: both picks score the whole pool at low and high
// (pool 50, head 30), so no pick breaks a tie by id. The two admitted
// neighbours are discovered oldest first, the reverse of the frame's order,
// so the graph line pins discovery order. The model opts out of the float
// lane (the dense lane dark). Rust twin: tests/recall_fetch_row_set_tests.rs.
//
// Recording: with GLK_FETCH_ROW_SET_RECORD_DIR set, the fixture test writes
// its transcript there under the fixture's file name instead of comparing.

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit
import EngramLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

/// Records the drawer tag of every candidate the scorer is called for.
private actor RowSetScoreLog {
    var tags: [String] = []
    func record(_ tag: String) { tags.append(tag) }
}

/// Scores a span by an FNV-1a hash of its text: deterministic, distinct per
/// span, independent of any id (the Rust twin computes the same logits).
private struct RowSetPairScorer: PairScorer {
    let profile: CrossEncoderProfile = .minilmL6
    let log: RowSetScoreLog
    var backend: String { "fixture" }
    func score(query: String, spans: [String]) async throws -> [Float] {
        let tag = spans.lazy.compactMap { span in
            span.split(separator: " ").first { $0.hasPrefix("tag") && $0.hasSuffix("zz") }
        }.first.map(String.init) ?? "untagged"
        await log.record(tag)
        return spans.map { span in
            var hash: UInt64 = 0xcbf2_9ce4_8422_2325
            for byte in span.utf8 { hash = (hash ^ UInt64(byte)) &* 0x0000_0100_0000_01b3 }
            return Float(hash % 100_000) / 1_000 - 50
        }
    }
}

/// The Lane A probe and every text's engram (the Rust twin's blocks are the same).
private let rowSetProbe = Engram(blocks: 0xA5A5_5A5A_F0F0_0F0F, 0x0123_4567_89AB_CDEF,
                                 0xFEDC_BA98_7654_3210, 0x3C3C_C3C3_9696_6969)

/// `probe` with its first `distance` bits flipped (block 0's low bits first):
/// exactly `distance` from it.
private func engram(_ probe: Engram, atDistance distance: Int) -> Engram {
    func mask(_ block: Int) -> UInt64 {
        let n = min(max(distance - 64 * block, 0), 64)
        return n == 64 ? UInt64.max : (UInt64(1) << UInt64(n)) - 1
    }
    return Engram(blocks: probe.block0 ^ mask(0), probe.block1 ^ mask(1),
                  probe.block2 ^ mask(2), probe.block3 ^ mask(3))
}

/// Every text embeds to `rowSetProbe`; the float lane opts out (the dense lane dark).
private struct RowSetProbeProvider: EmbeddingProvider {
    let modelID = "fetch-row-set-probe"
    let modelVersion = "1.0.0"
    func embed(_ text: String) async throws -> Engram { rowSetProbe }
    func embedFloat(_ text: String) async throws -> [Float] { [] }
}

/// One fixture drawer: its `Reconciled` count, room, Lane A and Lane B
/// distances (nil: no vector in that lane).
struct RowSetRow {
    let reconciled: Int
    let room: String
    let laneA: Int?
    let laneB: Int?
    init(_ reconciled: Int, _ room: String, laneA: Int? = nil, laneB: Int? = nil) {
        self.reconciled = reconciled
        self.room = room
        self.laneA = laneA
        self.laneB = laneB
    }
}

@Suite("Recall fetch row set: Lane B merged by id, admitted graph ranks, no buffer drop", .serialized)
struct RecallFetchRowSetTests {

    static let t0 = Date(timeIntervalSince1970: 1_700_000_000)
    /// One entity (`Reconciled`, a capitalised word after the first), so the
    /// structural fingerprint is not zero and Lane B runs.
    private static let query = "ledger Reconciled"
    /// limit 20 plans frontierK = min(max(20 × 4, 64), 256) = 80.
    static let frontierK = 80
    private static let laneBModelID = "distillation-features-v1"
    static let combos: [(CrossEncoderCandidatePick, CrossEncoderEffort)] =
        [(.legacy, .low), (.legacy, .high), (.score, .low), (.score, .high)]

    /// The shared fixture's rows in capture order (tag i is row i, event time t0 + i).
    static let fixtureRows: [RowSetRow] = [
        RowSetRow(3, "kept"),                     // 0: lexical, the tunnel anchor
        RowSetRow(2, "kept"),                     // 1: lexical
        RowSetRow(1, "kept", laneA: 70),          // 2: lexical and Lane A
        RowSetRow(4, "dropped"),                  // 3: excluded lexical
        RowSetRow(0, "dropped", laneA: 5),        // 4: excluded Lane A
        RowSetRow(0, "kept", laneA: 20, laneB: 8),  // 5: both lanes, Lane B nearer (8)
        RowSetRow(0, "kept", laneA: 12, laneB: 50), // 6: both lanes, Lane A nearer (12)
        RowSetRow(0, "kept", laneA: 30),          // 7: Lane A
        RowSetRow(0, "kept", laneB: 16),          // 8: Lane B
        RowSetRow(0, "dropped", laneB: 3),        // 9: excluded Lane B
        RowSetRow(0, "dropped"),                  // 10: excluded graph neighbour
        RowSetRow(0, "kept"),                     // 11: admitted graph neighbour, older
        RowSetRow(0, "kept"),                     // 12: admitted graph neighbour, newer
    ]
    /// Tunnels in filed order: the excluded neighbour first, then the older
    /// admitted one, then the newer.
    static let fixtureTunnels: [(Int, Int)] = [(0, 10), (0, 11), (0, 12)]

    struct Fixture {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let ids: [String]
        let tags: [String: String]
    }

    /// The query's structural fingerprint, as the fetch's sketch derives it.
    private func queryFingerprint(_ kit: GeniusLocusKit, _ handle: EstateHandle) async throws -> Engram {
        let (sketch, _) = await kit.unionBestSketch(
            request: request(directive: nil), handle: handle, now: Date(timeIntervalSince1970: 1_800_000_000))
        return try #require(sketch.queryFingerprint, "the query names an entity, so Lane B runs")
    }

    /// A fresh estate of `rows` and `tunnels` with its corpus and vector
    /// store. `throughVerb` captures through the GLK verb (the fixture's
    /// path); otherwise through the estate, which skips the per-capture
    /// lexicon fold the fetch does not read (the 512-neighbour estate).
    func openEstate(owner: String, rows: [RowSetRow], tunnels: [(Int, Int)],
                    throughVerb: Bool = true) async throws -> Fixture {
        let kit = GeniusLocusKit()
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: credentials, now: Self.t0)
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: RowSetProbeProvider())])
        let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vectorStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectors = VectorStore(storage: vectorStorage)
        let modelID = await corpus.modelID
        try await kit.registerCorpus(corpus, for: handle)
        let fingerprint = try await queryFingerprint(kit, handle)
        let estate = try await kit.estate(for: handle)
        var ids: [String] = []
        var tags: [String: String] = [:]
        for (i, row) in rows.enumerated() {
            let words = ["entry", "tag\(i)zz"] + Array(repeating: "Reconciled", count: row.reconciled)
            let content = words.joined(separator: " ")
            let frame = CaptureFrame(content: content, channel: .typed, room: row.room,
                                     latticeAnchor: .udc("000"), addedBy: "recall-fetch-row-set",
                                     embeddingModelID: "test-model-v1",
                                     eventTime: Self.t0.addingTimeInterval(TimeInterval(i)))
            let drawer = throughVerb ? try await kit.capture(handle, frame, now: Self.t0.addingTimeInterval(TimeInterval(i))) : try await estate.capture(frame, now: Self.t0.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            if let d = row.laneA {
                try await vectors.addVector(itemID: drawer.id, engram: engram(rowSetProbe, atDistance: d),
                                            modelID: modelID, modelVersion: "1.0.0", filedAt: Self.t0)
            }
            if let d = row.laneB {
                try await vectors.addVector(itemID: drawer.id, engram: engram(fingerprint, atDistance: d),
                                            modelID: Self.laneBModelID, modelVersion: "1", filedAt: Self.t0)
            }
            tags[drawer.id] = "tag\(i)zz"
            ids.append(drawer.id)
        }
        for (k, (source, target)) in tunnels.enumerated() {
            // Tunnels are read in filed order; fixed increasing instants keep
            // that order identical to the fixture list without a wall-clock wait.
            _ = try await estate.capture(TunnelCaptureFrame(
                sourceWing: rows[source].room, sourceRoom: rows[source].room,
                targetWing: rows[target].room, targetRoom: rows[target].room,
                label: "row-set-link-\(k)", addedBy: "recall-fetch-row-set",
                sourceDrawerId: ids[source], targetDrawerId: ids[target]), now: Self.t0.addingTimeInterval(TimeInterval(rows.count + k)))
        }
        await kit.registerVectorStore(vectors, for: handle)
        return Fixture(kit: kit, handle: handle, ids: ids, tags: tags)
    }

    func request(directive: RerankDirective?, shape: RecallShape? = nil) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [.inRoom("kept")], hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 20,
            fallback: .failClosed, queryText: Self.query, origin: .internal,
            recallShape: shape, frontierK: nil, rerankDirective: directive)
    }

    /// The Hamming list under a Jaccard Shape: both lanes read the Shape's
    /// binary metric, Lane A scored by its exact similarity, Lane B `1 − d/256`
    /// from its distance (written `d` here as `256 − 256 × score`, rounded).
    func jaccardTranscript(_ fx: Fixture) async throws -> [String] {
        await fx.kit.setRecallSettings(RecallSettings(effort: .low, candidatePick: nil))
        let cap = RecallSettings.bm25ListCap(effort: .low, frontierK: Self.frontierK)
        let (_, f) = try await fx.kit.planAndFetchUnionBest(
            fx.handle, request(directive: nil, shape: RecallShape(binaryMetric: "jaccard")),
            frontierK: Self.frontierK, bm25ListCap: cap, now: Date(timeIntervalSince1970: 1_800_000_000))
        let hamming = f.vectorHits.enumerated().map { entry in
            "\(fx.tags[entry.element.id] ?? "untagged"):\(entry.offset + 1):d\(Int((256 - entry.element.score.final * 256).rounded()))"
        }
        return ["# row-set jaccard effort=low", "hamming \(hamming.count) " + hamming.joined(separator: " ")]
    }

    func fetch(_ fx: Fixture, effort: CrossEncoderEffort) async throws -> RecallFetched {
        let cap = RecallSettings.bm25ListCap(effort: effort, frontierK: Self.frontierK)
        let (plan, f) = try await fx.kit.planAndFetchUnionBest(
            fx.handle, request(directive: nil), frontierK: Self.frontierK, bm25ListCap: cap, now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(plan.frontierK == Self.frontierK && plan.fetchKey.bm25ListCap == cap)
        return f
    }

    /// One pick and level: the Hamming list, the graph ranks, the BM25 cut,
    /// the pool rows, then an applied rerank's scored set, the hits' lane
    /// ranks and the report.
    func comboTranscript(_ fx: Fixture, pick: CrossEncoderCandidatePick,
                         effort: CrossEncoderEffort) async throws -> [String] {
        await fx.kit.setRecallSettings(RecallSettings(effort: effort, candidatePick: pick))
        let f = try await fetch(fx, effort: effort)
        let scores = f.vectorHits.map(\.score.final)
        #expect(Set(scores).count == scores.count, "\(effort): two Hamming entries share a score")
        let tag = { (id: String) in fx.tags[id] ?? "untagged" }
        var lines = ["# row-set pick=\(pick.rawValue) effort=\(effort.rawValue)"]
        // Each Hamming entry with its 1-based position and its distance (the
        // similarity is `1 − d/256`, so the distance is exact).
        let hamming = f.vectorHits.enumerated().map { entry in
            "\(tag(entry.element.id)):\(entry.offset + 1):d\(Int((256 - entry.element.score.final * 256).rounded()))"
        }
        lines.append("hamming \(hamming.count) " + hamming.joined(separator: " "))
        let graph = f.graphHits.enumerated().map { "\(tag($0.element.id)):\($0.offset + 1)" }
        lines.append("graph \(graph.count) " + graph.joined(separator: " "))
        let cut = f.bm25Hits.map { tag($0.id) }
        lines.append("cut \(cut.count) " + cut.joined(separator: " "))
        let pool = f.drawerIndex.keys.map(tag).sorted()
        lines.append("pool \(pool.count) " + pool.joined(separator: " "))

        let log = RowSetScoreLog()
        await fx.kit.registerPairScorer(RowSetPairScorer(log: log), for: fx.handle)
        let result = try await fx.kit.recall(fx.handle, request(directive: .apply(reason: "fetch-row-set")), now: Date(timeIntervalSince1970: 1_800_000_000))
        let calls = await log.tags
        lines.append("scored \(calls.count) " + calls.sorted().joined(separator: " "))
        // Every hit's supply-lane ranks, hits by tag.
        let lanes = result.hits.map { hit -> String in
            let ranks = result.laneRanks[hit.id] ?? [:]
            let parts = ["locus", "graph", "bm25", "hamming", "dense"].compactMap { key in
                ranks[key].map { "\(key)=\($0)" }
            }
            return "\(tag(hit.id))[\(parts.joined(separator: ","))]"
        }.sorted()
        lines.append("lanes \(lanes.count) " + lanes.joined(separator: " "))
        lines.append("degraded \(result.degradedStages.joined(separator: ","))")
        if let r = result.crossEncoder {
            lines.append("report status=\(r.status.rawValue) pool=\(r.pool) head=\(r.head) scored=\(r.scored)")
        } else {
            lines.append("report nil")
        }
        return lines
    }
}

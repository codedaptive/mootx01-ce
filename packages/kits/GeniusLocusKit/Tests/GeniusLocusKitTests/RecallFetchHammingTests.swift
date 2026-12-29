// RecallFetchHammingTests.swift
//
// The union-best fetch's Hamming cut and the compute stage's row set under a
// filtering frame (the row set follows GENIUSLOCUSKIT_SPEC § Pool ceiling).
//
// - Both ports cut the Hamming lane at frontierK on the rows the frame
//   admits: a frame-excluded row holds no `hamming` rank and no place in the
//   cut.
// - Both ports build the compute stage's rows (the pool the cross-encoder
//   picks from, the fills, the hits) from every lane's proposals before the
//   caps: a row ranked beyond a lane's cut is a pool row with no lane rank.
// - The cross-port fixture Tests/Conformance/recall_fetch_hamming_filtered_fixture.txt
//   pins the Hamming ranks, the BM25 cut, the pool rows, the scored set and
//   the report for both candidate picks at low and high.
//
// The fixture estate is id-free (capture mints ids at random). The corpus's
// one model gives every text the same engram `probe`, so the query probe is
// `probe`; each vector row is stored as `probe` with its first `d` bits
// flipped, so its Hamming distance is exactly `d` and no two rows share a
// Hamming score (each transcript asserts it). 60 `dropped` rows sit at
// distances 1 to 60 and also carry the query's weighted word, so a fetch that
// cuts before the frame fills its Hamming cut (and its lexical list) with
// them; 100 `kept` rows sit at distances 61 to 160, so 20 admissible rows fall
// beyond the cut of 80. No admissible row carries a weighted query word in
// the fixture, so every pool row has one lane rank (its Hamming rank) and one
// raw score (its Hamming similarity), both distinct: neither pick breaks a tie
// by id. 40 `kept` rows have no vector and match nothing. The model opts out
// of the float lane (the dense lane dark), and nothing is stored under the
// structural fingerprint model (Lane B lists nothing). Ids are written as the
// drawer's `tag<i>zz` token. Rust twin: tests/recall_fetch_hamming_tests.rs.
//
// Recording: with GLK_FETCH_HAMMING_RECORD_DIR set, the fixture test writes
// its transcript there under the fixture's file name instead of comparing.
//
// The @Test cases live in RecallFetchHammingTests+Cuts.swift.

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
actor HammingScoreLog {
    var tags: [String] = []
    func record(_ tag: String) { tags.append(tag) }
}

/// Scores a span by an FNV-1a hash of its text: deterministic, distinct per
/// span, independent of any id (the Rust twin computes the same logits).
struct HammingPairScorer: PairScorer {
    let profile: CrossEncoderProfile = .minilmL6
    let log: HammingScoreLog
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

/// The query probe and every text's engram: a fixed mixed bit pattern (the
/// Rust twin's blocks are the same).
private let hammingProbe = Engram(blocks: 0xA5A5_5A5A_F0F0_0F0F, 0x0123_4567_89AB_CDEF,
                                  0xFEDC_BA98_7654_3210, 0x3C3C_C3C3_9696_6969)

/// `hammingProbe` with its first `distance` bits flipped (block 0's low bits
/// first): exactly `distance` from the probe.
private func engram(atDistance distance: Int) -> Engram {
    func mask(_ block: Int) -> UInt64 {
        let n = min(max(distance - 64 * block, 0), 64)
        return n == 64 ? UInt64.max : (UInt64(1) << UInt64(n)) - 1
    }
    return Engram(blocks: hammingProbe.block0 ^ mask(0), hammingProbe.block1 ^ mask(1),
                  hammingProbe.block2 ^ mask(2), hammingProbe.block3 ^ mask(3))
}

/// Every text embeds to `hammingProbe`; the float lane opts out (the dense
/// lane dark).
private struct ConstantProbeProvider: EmbeddingProvider {
    let modelID = "fetch-hamming-probe"
    let modelVersion = "1.0.0"
    func embed(_ text: String) async throws -> Engram { hammingProbe }
    func embedFloat(_ text: String) async throws -> [Float] { [] }
}

/// One fixture drawer: its `reconciled` count, `filler` count, room and
/// Hamming distance from the probe (nil: no vector).
private struct HammingRow {
    let reconciled: Int
    let filler: Int
    let room: String
    let distance: Int?
}

@Suite("Recall fetch Hamming: the Hamming cut and the pool rows against the frame", .serialized)
struct RecallFetchHammingTests {

    static let t0 = Date(timeIntervalSince1970: 1_700_000_000)
    static let query = "ledger reconciled"
    /// limit 20 plans frontierK = min(max(20 × 4, 64), 256) = 80, the Hamming cut.
    static let frontierK = 80
    static let combos: [(CrossEncoderCandidatePick, CrossEncoderEffort)] =
        [(.legacy, .low), (.legacy, .high), (.score, .low), (.score, .high)]

    /// The estate's rows in capture order (tag i is row i).
    /// - 60 dropped rows at distances 1 to 60, each with `reconciled` once.
    /// - `keptMatches` kept rows with `reconciled` 1 + j / 19 times and
    ///   1 + 7 × (j mod 19) fillers and no vector (the structural test's
    ///   lexical lane; the fixture has none).
    /// - 100 kept rows at distances 61 to 160, one filler.
    /// - 40 kept rows with no vector, one filler.
    private static func rows(keptMatches: Int) -> [HammingRow] {
        var rows = (0..<60).map { j in HammingRow(reconciled: 1, filler: 0, room: "dropped", distance: 1 + j) }
        rows += (0..<keptMatches).map { j in
            HammingRow(reconciled: 1 + j / 19, filler: 1 + 7 * (j % 19), room: "kept", distance: nil)
        }
        rows += (0..<100).map { j in HammingRow(reconciled: 0, filler: 1, room: "kept", distance: 61 + j) }
        rows += (0..<40).map { _ in HammingRow(reconciled: 0, filler: 1, room: "kept", distance: nil) }
        return rows
    }

    struct Fixture {
        let kit: GeniusLocusKit
        let handle: EstateHandle
        let tags: [String: String]
        let rooms: [String: String]
        let distances: [String: Int]
    }

    /// A fresh estate of `rows(keptMatches:)` with its corpus and vector store.
    func openEstate(owner: String, keptMatches: Int) async throws -> Fixture {
        let kit = GeniusLocusKit()
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: credentials, now: Self.t0)
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: ConstantProbeProvider())])
        let vectorStorage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await vectorStorage.migrate(to: VectorStore.schemaDeclaration)
        let vectors = VectorStore(storage: vectorStorage)
        let modelID = await corpus.modelID
        var tags: [String: String] = [:]
        var rooms: [String: String] = [:]
        var distances: [String: Int] = [:]
        for (i, row) in Self.rows(keptMatches: keptMatches).enumerated() {
            let words = ["entry", "tag\(i)zz", "ledger"]
                + Array(repeating: "reconciled", count: row.reconciled)
                + Array(repeating: "filler", count: row.filler)
            let content = words.joined(separator: " ")
            let frame = CaptureFrame(content: content, channel: .typed, room: row.room,
                                     latticeAnchor: .udc("000"), addedBy: "recall-fetch-hamming",
                                     embeddingModelID: "test-model-v1")
            let drawer = try await kit.capture(handle, frame, now: Self.t0.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            if let d = row.distance {
                try await vectors.addVector(itemID: drawer.id, engram: engram(atDistance: d),
                                            modelID: modelID, modelVersion: "1.0.0", filedAt: Self.t0)
                distances[drawer.id] = d
            }
            tags[drawer.id] = "tag\(i)zz"
            rooms[drawer.id] = row.room
        }
        try await kit.registerCorpus(corpus, for: handle)
        await kit.registerVectorStore(vectors, for: handle)
        return Fixture(kit: kit, handle: handle, tags: tags, rooms: rooms, distances: distances)
    }

    /// The frame that excludes every `dropped` drawer.
    private static let keptOnly: [LocusKit.Filter] = [.inRoom("kept")]

    func request(directive: RerankDirective?) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: Self.keptOnly, hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 20,
            fallback: .failClosed, queryText: Self.query, origin: .internal,
            frontierK: nil, rerankDirective: directive)
    }

    func fetch(_ fx: Fixture, effort: CrossEncoderEffort) async throws -> RecallFetched {
        let cap = RecallSettings.bm25ListCap(effort: effort, frontierK: Self.frontierK)
        let (plan, f) = try await fx.kit.planAndFetchUnionBest(
            fx.handle, request(directive: nil), frontierK: Self.frontierK, bm25ListCap: cap, now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(plan.frontierK == Self.frontierK && plan.fetchKey.bm25ListCap == cap)
        return f
    }

    /// One pick and level: the Hamming ranks, the BM25 cut, the pool rows,
    /// then an applied rerank's scored set and report.
    func comboTranscript(_ fx: Fixture, pick: CrossEncoderCandidatePick,
                                 effort: CrossEncoderEffort) async throws -> [String] {
        await fx.kit.setRecallSettings(RecallSettings(effort: effort, candidatePick: pick))
        let f = try await fetch(fx, effort: effort)
        // The precondition that keeps the transcript id-free: no two Hamming
        // rows share a score, and no admissible row has a lexical score.
        let scores = f.vectorHits.map(\.score.final)
        #expect(Set(scores).count == scores.count, "\(effort): two Hamming rows share a score")
        #expect(f.lexicalRankByID.isEmpty, "\(effort): the fixture's admissible rows carry no weighted query word")
        let tag = { (id: String) in fx.tags[id] ?? "untagged" }
        var lines = ["# kept-only pick=\(pick.rawValue) effort=\(effort.rawValue)"]
        let hamming = f.vectorHits.enumerated().map { "\(tag($0.element.id)):\($0.offset + 1)" }
        lines.append("hamming \(hamming.count) " + hamming.joined(separator: " "))
        let cut = f.bm25Hits.map { tag($0.id) }
        lines.append("cut \(cut.count) " + cut.joined(separator: " "))
        // The pool rows: the compute stage's rows the frame admits.
        let pool = f.drawerIndex.keys.map(tag).sorted()
        lines.append("pool \(pool.count) " + pool.joined(separator: " "))

        let log = HammingScoreLog()
        await fx.kit.registerPairScorer(HammingPairScorer(log: log), for: fx.handle)
        let result = try await fx.kit.recall(fx.handle, request(directive: .apply(reason: "fetch-hamming")), now: Date(timeIntervalSince1970: 1_800_000_000))
        let calls = await log.tags
        lines.append("scored \(calls.count) " + calls.sorted().joined(separator: " "))
        lines.append("degraded \(result.degradedStages.joined(separator: ","))")
        if let r = result.crossEncoder {
            lines.append("report status=\(r.status.rawValue) pool=\(r.pool) head=\(r.head) scored=\(r.scored)")
        } else {
            lines.append("report nil")
        }
        return lines
    }
}

// RecallFetchOrderTests.swift
//
// The union-best fetch's lexical order against the frame (decision record
// docs/decisions/DECISION_RECALL_FETCH_ADMISSIBILITY_ORDER_2026-10-04.md).
//
// The unfiltered gate: on an unfiltered frame the fetch and the applied
// rerank equal the transcript recorded before the fetch-order change
// (Tests/Fixtures/recall_fetch_order_unfiltered_swift.txt), for both
// candidate picks at effort low and high. The fixture is never re-recorded.
//
// The filtered gate: under a frame that admits the room `kept` only, the
// lexical ranks, the BM25 cut list, the scored set and the report equal the
// cross-port fixture Tests/Conformance/recall_fetch_filtered_frame_fixture.txt
// in both ports, and no frame-excluded row holds a lexical rank or a place in
// the cut (both ports rank and cut the admissible lexical hits only).
//
// The fixture estate is built so nothing in the output depends on the drawer
// ids, which capture mints at random. The corpus quantizes every BM25 impact
// to 0.01, so equal scores are common, and the score pick breaks a tie by
// id. So the rows that can reach a rank, the cut or the pool are 47 `kept`
// drawers whose `reconciled` term frequency and length are spread so no two
// share a quantized score (each transcript asserts it). The filtered estate
// adds 60 short `dropped` drawers that outscore most of them: a fetch that
// ranks before the frame fills its cut with them. 200 drawers carry no
// weighted query term (`ledger` is in every drawer and weighs nothing). The
// corpus's one model opts out of the float lane (the dense lane dark), with no
// vector store or span source, so the lexical lane is the only lane a question
// reads. Ids are written as the drawer's `tag<i>zz` token. Rust twin:
// tests/recall_fetch_order_tests.rs.
//
// Recording: with GLK_FETCH_ORDER_RECORD_DIR set, each test writes its
// transcript there under the fixture's file name instead of comparing.

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import SynapseKit
import EngramLib
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

/// Records the drawer tag of every candidate the scorer is called for.
private actor FetchOrderScoreLog {
    var tags: [String] = []
    func record(_ tag: String) { tags.append(tag) }
}

/// Scores a span by an FNV-1a hash of its text: deterministic, distinct per
/// span, independent of any id (the Rust twin computes the same logits).
private struct FetchOrderPairScorer: PairScorer {
    let profile: CrossEncoderProfile = .minilmL6
    let log: FetchOrderScoreLog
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

/// A provider with no float lane: `embedFloat` returns `[]`, which the corpus
/// reports as `unavailableProviderOptOut` (the dense lane dark), and every
/// engram is the zero engram. The Rust twin's provider is the same.
private struct FloatOptOutProvider: EmbeddingProvider {
    let modelID = "fetch-order-opt-out"
    let modelVersion = "1.0.0"
    func embed(_ text: String) async throws -> Engram { .zero }
    func embedFloat(_ text: String) async throws -> [Float] { [] }
}

/// One fixture drawer: its `reconciled` count, `filler` count, room and
/// sensitivity.
struct FetchOrderRow {
    let reconciled: Int
    let filler: Int
    let room: String
    var sensitivity: AdjectiveSensitivity = .normal
}

@Suite("Recall fetch order: the lexical lane against the frame", .serialized)
struct RecallFetchOrderTests {

    private static let t0 = Date(timeIntervalSince1970: 1_700_000_000)
    static let query = "ledger reconciled"
    /// limit 20 plans frontierK = min(max(20 × 4, 64), 256) = 80.
    static let frontierK = 80
    /// The kept drawers that carry `reconciled`; every one is admissible.
    static let keptMatches = 47
    private static let combos: [(CrossEncoderCandidatePick, CrossEncoderEffort)] =
        [(.legacy, .low), (.legacy, .high), (.score, .low), (.score, .high)]

    /// The estate's rows in capture order (tag i is row i).
    /// - Kept matches j < 47: `reconciled` 1 + j / 19 times and 1 + 7 × (j mod 19)
    ///   fillers, so no two share a quantized BM25 score.
    /// - With `withDropped`, 60 dropped matches: `reconciled` once, no filler
    ///   (short, so they outscore every kept match but three).
    /// - 200 kept drawers with no `reconciled` and one filler.
    /// - With `withRestricted`, one short restricted kept match last (above
    ///   the default sensitivity ceiling, so the frame withholds it).
    /// `keptMatchCount` above 47 adds kept matches on the same formula (their
    /// scores may tie; the content tie-break orders them without an id).
    static func rows(withDropped: Bool, withRestricted: Bool = false,
                             keptMatchCount: Int = keptMatches) -> [FetchOrderRow] {
        var rows = (0..<keptMatchCount).map { j in
            FetchOrderRow(reconciled: 1 + j / 19, filler: 1 + 7 * (j % 19), room: "kept")
        }
        if withDropped {
            rows += (0..<60).map { _ in FetchOrderRow(reconciled: 1, filler: 0, room: "dropped") }
        }
        rows += (0..<200).map { _ in FetchOrderRow(reconciled: 0, filler: 1, room: "kept") }
        if withRestricted {
            rows.append(FetchOrderRow(reconciled: 1, filler: 0, room: "kept", sensitivity: .restricted))
        }
        return rows
    }

    private static func fixtureURL(_ folder: String, _ name: String) -> URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("\(folder)/\(name)")
    }

    /// A fresh estate of `rows(withDropped:)`; returns id → tag and id → room.
    func openEstate(owner: String, withDropped: Bool, withRestricted: Bool = false,
                            keptMatchCount: Int = keptMatches) async throws
        -> (kit: GeniusLocusKit, handle: EstateHandle, tags: [String: String], rooms: [String: String]) {
        let kit = GeniusLocusKit()
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: credentials, now: Self.t0)
        // The corpus needs one model; this one opts out of the float lane,
        // so the dense lane is dark and no lane but the lexical one ranks a row.
        let corpus = try await attachedCorpus(kit, handle, models: [.lsa(provider: FloatOptOutProvider())])
        var tags: [String: String] = [:]
        var rooms: [String: String] = [:]
        for (i, row) in Self.rows(withDropped: withDropped, withRestricted: withRestricted,
                                  keptMatchCount: keptMatchCount).enumerated() {
            let words = ["entry", "tag\(i)zz", "ledger"]
                + Array(repeating: "reconciled", count: row.reconciled)
                + Array(repeating: "filler", count: row.filler)
            let content = words.joined(separator: " ")
            let frame = CaptureFrame(content: content, channel: .typed, room: row.room,
                                     latticeAnchor: .udc("000"), addedBy: "recall-fetch-order",
                                     embeddingModelID: "test-model-v1", sensitivity: row.sensitivity)
            let drawer = try await kit.capture(handle, frame, now: Self.t0.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            tags[drawer.id] = "tag\(i)zz"
            rooms[drawer.id] = row.room
        }
        try await kit.registerCorpus(corpus, for: handle)
        return (kit, handle, tags, rooms)
    }

    func request(_ chain: [LocusKit.Filter], directive: RerankDirective?) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: chain, hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 20,
            fallback: .failClosed, queryText: Self.query, origin: .internal,
            frontierK: nil, rerankDirective: directive)
    }

    private static func bits(_ value: Float) -> String {
        value.isNaN ? "nan" : String(value.bitPattern, radix: 16)
    }

    /// One pick and level: the fetch's lexical ranks and BM25 cut list, then
    /// an applied rerank's scored set and report. `withHits` adds every hit
    /// with its exact score bits and lane ranks (the per-port record only).
    private func comboTranscript(
        kit: GeniusLocusKit, handle: EstateHandle, tags: [String: String], frameLabel: String,
        chain: [LocusKit.Filter], pick: CrossEncoderCandidatePick, effort: CrossEncoderEffort, withHits: Bool
    ) async throws -> [String] {
        await kit.setRecallSettings(RecallSettings(effort: effort, candidatePick: pick))
        let cap = RecallSettings.bm25ListCap(effort: effort, frontierK: Self.frontierK)
        let (plan, f) = try await kit.planAndFetchUnionBest(
            handle, request(chain, directive: nil), frontierK: Self.frontierK, bm25ListCap: cap, now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(plan.frontierK == Self.frontierK && plan.fetchKey.bm25ListCap == cap)
        // The precondition that keeps the transcript id-free: no two ranked
        // rows share a lexical score, so the score pick never breaks a tie by id.
        let scores = Array(f.lexicalScoreByID.values)
        #expect(Set(scores).count == scores.count, "\(frameLabel) \(effort): two ranked rows share a BM25 score")
        var lines = ["# \(frameLabel) pick=\(pick.rawValue) effort=\(effort.rawValue)"]
        let lexical = f.lexicalRankByID.sorted { $0.value < $1.value }
            .map { "\(tags[$0.key] ?? "untagged"):\($0.value)" }
        lines.append("lexical \(lexical.count) " + lexical.joined(separator: " "))
        let cut = f.bm25Hits.map { tags[$0.id] ?? "untagged" }
        lines.append("cut \(cut.count) " + cut.joined(separator: " "))

        let log = FetchOrderScoreLog()
        await kit.registerPairScorer(FetchOrderPairScorer(log: log), for: handle)
        let result = try await kit.recall(handle, request(chain, directive: .apply(reason: "fetch-order")), now: Date(timeIntervalSince1970: 1_800_000_000))
        let calls = await log.tags
        lines.append("scored \(calls.count) " + calls.sorted().joined(separator: " "))
        if withHits {
            // The hits by final descending, then by tag: the result's own order
            // except inside an exact tie, which the Ranker breaks by the random
            // id, so the position of a tied hit is not id-free.
            let ordered = result.hits.sorted {
                if $0.score.final != $1.score.final { return $0.score.final > $1.score.final }
                return (tags[$0.id] ?? "") < (tags[$1.id] ?? "")
            }
            for hit in ordered {
                let lanes = (result.laneRanks[hit.id] ?? [:]).sorted { $0.key < $1.key }
                    .map { "\($0.key)=\($0.value)" }.joined(separator: ",")
                lines.append("hit \(tags[hit.id] ?? "untagged") final=\(Self.bits(hit.score.final)) cross=\(Self.bits(hit.score.cross)) bm25=\(Self.bits(hit.score.bm25)) lanes=\(lanes)")
            }
        }
        lines.append("degraded \(result.degradedStages.joined(separator: ","))")
        if let r = result.crossEncoder {
            lines.append("report status=\(r.status.rawValue) pool=\(r.pool) head=\(r.head) scored=\(r.scored)")
        } else {
            lines.append("report nil")
        }
        return lines
    }

    /// Every pick and level on one fresh estate under `chain`.
    func transcript(owner: String, withDropped: Bool, frameLabel: String,
                            chain: [LocusKit.Filter], withHits: Bool) async throws -> String {
        let (kit, handle, tags, _) = try await openEstate(owner: owner, withDropped: withDropped)
        var lines: [String] = []
        for (pick, effort) in Self.combos {
            lines += try await comboTranscript(kit: kit, handle: handle, tags: tags, frameLabel: frameLabel,
                                               chain: chain, pick: pick, effort: effort, withHits: withHits)
        }
        return lines.joined(separator: "\n") + "\n"
    }

    /// Compare `text` with the fixture, or write it when recording.
    func check(_ text: String, folder: String, name: String) throws {
        if let dir = ProcessInfo.processInfo.environment["GLK_FETCH_ORDER_RECORD_DIR"], !dir.isEmpty {
            try text.write(to: URL(fileURLWithPath: dir).appendingPathComponent(name), atomically: true, encoding: .utf8)
            return
        }
        let recorded = try String(contentsOf: Self.fixtureURL(folder, name), encoding: .utf8)
        #expect(text == recorded)
    }

    /// The frame that excludes every `dropped` drawer.
    static let keptOnly: [LocusKit.Filter] = [.inRoom("kept")]
}

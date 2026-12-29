// RecallEffortByteIdentityTests.swift
//
// The byte-identity gate of the recall effort setting: with the candidate
// pick set to `legacy` and the effort unset (and again with the effort set
// to `low`), a recall's output equals the transcript recorded on the head
// before the setting existed (Tests/Fixtures/recall_effort_legacy_low.txt).
//
// The fixture estate is built so nothing in the output depends on the drawer
// ids, which the capture path mints at random: unique contents of distinct
// lengths (so the lexical order has no tie the content tie-break does not
// settle), a scorer whose logit is a hash of the span text, and the scored
// rows written as a set (the BM25 and dense rows that share a best lane rank
// are ordered by id inside the pool). Ids are written as the drawer's
// `tag<i>zz` token.
//
// Each transcript holds a plain recall (no directive, the BM25 list cap at
// its low value) and an applied rerank (the scorer's call order is the
// pool's membership, then the hits with their exact score bits and the
// report).
//
// The fixture was recorded on the product code from just before the recall
// effort setting was added, committed together with this test, and is never
// re-recorded: it is the output before the setting existed.

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

/// Scores a span by an FNV-1a hash of its text: deterministic, distinct per
/// span, independent of any id. Records the drawer tag of every call in order.
private actor ByteIdentityScoreLog {
    var tags: [String] = []
    func record(_ tag: String) { tags.append(tag) }
}

private struct ByteIdentityPairScorer: PairScorer {
    let profile: CrossEncoderProfile = .minilmL6
    let log: ByteIdentityScoreLog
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

@Suite("Recall effort byte identity", .serialized)
struct RecallEffortByteIdentityTests {

    private static let t0 = Date(timeIntervalSince1970: 1_700_000_000)
    private static let query = "ledger reconciled clerk"

    private static var fixtureURL: URL {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .appendingPathComponent("Fixtures/recall_effort_legacy_low.txt")
    }

    /// 120 drawers with unique contents of distinct lengths; every drawer
    /// carries `ledger`, every third `reconciled`, every fifth `clerk`.
    private func openEstate(owner: String) async throws -> (kit: GeniusLocusKit, handle: EstateHandle, tags: [String: String]) {
        let kit = GeniusLocusKit()
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: credentials, now: Self.t0)
        let corpus = try await attachedCorpus(kit, handle)
        var tags: [String: String] = [:]
        for i in 0..<120 {
            var words = ["entry", "tag\(i)zz", "ledger"]
            if i % 3 == 0 { words.append("reconciled") }
            if i % 5 == 0 { words.append("clerk") }
            words += (0...i).map { "w\(i)x\($0)" }
            let content = words.joined(separator: " ")
            let frame = CaptureFrame(content: content, channel: .typed, room: "recall-effort-identity",
                                     latticeAnchor: .udc("000"), addedBy: "recall-effort-identity",
                                     embeddingModelID: "test-model-v1")
            let drawer = try await kit.capture(handle, frame, now: Self.t0.addingTimeInterval(TimeInterval(i)))
            // Clear the facts capture wrote: BM25 reads them, and the legacy fixture
            // holds the output over the content alone, byte for byte.
            try await kit.setSSCFacts(in: handle, nil, for: drawer.id, now: Self.t0)
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
            tags[drawer.id] = "tag\(i)zz"
        }
        try await kit.registerCorpus(corpus, for: handle)
        return (kit, handle, tags)
    }

    private func request(directive: RerankDirective?) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [], hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 20,
            fallback: .failClosed, queryText: Self.query, origin: .internal,
            frontierK: nil, rerankDirective: directive)
    }

    private static func bits(_ value: Float) -> String {
        value.isNaN ? "nan" : String(value.bitPattern, radix: 16)
    }

    /// The id-free transcript of one recall.
    private func transcript(_ label: String, _ result: GLKRecallResult, tags: [String: String], calls: [String]?) -> [String] {
        var lines = ["# \(label)"]
        // The scored set, sorted: the pool's order among rows with the same
        // best lane rank (one BM25 row and one dense row per rank) is decided
        // by their random ids, so only the membership is id-free.
        if let calls { lines.append("scored \(calls.count) " + calls.sorted().joined(separator: " ")) }
        for (index, hit) in result.hits.enumerated() {
            let lanes = (result.laneRanks[hit.id] ?? [:]).sorted { $0.key < $1.key }
                .map { "\($0.key)=\($0.value)" }.joined(separator: ",")
            lines.append("hit \(index) \(tags[hit.id] ?? "untagged") final=\(Self.bits(hit.score.final)) cross=\(Self.bits(hit.score.cross)) bm25=\(Self.bits(hit.score.bm25)) lanes=\(lanes)")
        }
        lines.append("degraded \(result.degradedStages.joined(separator: ","))")
        if let r = result.crossEncoder {
            lines.append("report status=\(r.status.rawValue) requested=\(r.requested) reason=\(r.reason ?? "nil") profile=\(r.profileID) backend=\(r.backend ?? "nil") pool=\(r.pool) head=\(r.head) spans=\(r.spans) scored=\(r.scored) cold=\(r.coldLoad)")
        } else {
            lines.append("report nil")
        }
        return lines
    }

    /// The plain recall and the applied rerank on a fresh estate, after
    /// `configure` has set the kit's recall settings.
    private func runTranscript(owner: String, configure: (GeniusLocusKit) async throws -> Void) async throws -> String {
        let (kit, handle, tags) = try await openEstate(owner: owner)
        try await configure(kit)
        var lines: [String] = []
        let plain = try await kit.recall(handle, request(directive: nil), now: Self.t0.addingTimeInterval(3_600))
        lines += transcript("plain", plain, tags: tags, calls: nil)
        let log = ByteIdentityScoreLog()
        await kit.registerPairScorer(ByteIdentityPairScorer(log: log), for: handle)
        let applied = try await kit.recall(handle, request(directive: .apply(reason: "fixture")), now: Self.t0.addingTimeInterval(3_600))
        lines += transcript("apply", applied, tags: tags, calls: await log.tags)
        return lines.joined(separator: "\n") + "\n"
    }

    // slow: all 120 distinct-length bodies contribute to the recorded transcript's exact score bits and ranks.
    @Test("legacy pick with the effort unset equals the output recorded before the setting existed")
    func legacyUnsetMatchesRecorded() async throws {
        let text = try await runTranscript(owner: "effort-identity-unset") { kit in
            await kit.setRecallSettings(RecallSettings(effort: nil, candidatePick: .legacy))
        }
        let recorded = try String(contentsOf: Self.fixtureURL, encoding: .utf8)
        #expect(text == recorded)
    }

    // slow: the same 120-body golden transcript must preserve exact score bits and ranks with explicit low effort.
    @Test("legacy pick with the effort set to low equals the recorded output too")
    func legacyLowMatchesRecorded() async throws {
        let text = try await runTranscript(owner: "effort-identity-low") { kit in
            await kit.setRecallSettings(RecallSettings(effort: .low, candidatePick: .legacy))
        }
        let recorded = try String(contentsOf: Self.fixtureURL, encoding: .utf8)
        #expect(text == recorded)
    }

    // slow: two complete 120-body estates prove that score-pick and medium-effort controls both differ from the golden transcript.
    @Test("the gate discriminates: the score pick and the medium level each change the transcript")
    func otherSettingsDiffer() async throws {
        let recorded = try String(contentsOf: Self.fixtureURL, encoding: .utf8)
        let score = try await runTranscript(owner: "effort-identity-score") { kit in
            await kit.setRecallSettings(RecallSettings(effort: nil, candidatePick: .score))
        }
        #expect(score != recorded)
        let medium = try await runTranscript(owner: "effort-identity-medium") { kit in
            await kit.setRecallSettings(RecallSettings(effort: .medium, candidatePick: .legacy))
        }
        #expect(medium != recorded)
        #expect(medium.contains("pool=100 head=60"))
    }
}

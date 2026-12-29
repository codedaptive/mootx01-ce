// RecallEffortDirectorTests.swift
//
// The "levels" and "director" cases of RecallSettingsTests.swift: each effort level
// through the director, the BM25 cap in the fetch and the applied rerank report.

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

@Suite("Recall effort in the director", .serialized)
struct RecallEffortDirectorTests {

    private static let t0 = Date(timeIntervalSince1970: 1_700_000_000)

    private actor Calls {
        var count = 0
        func bump() { count += 1 }
    }

    private struct CountingScorer: PairScorer {
        let profile: CrossEncoderProfile = .minilmL6
        let calls: Calls
        var backend: String { "counting" }
        func score(query: String, spans: [String]) async throws -> [Float] {
            await calls.bump()
            return spans.map { Float($0.utf8.count % 97) }
        }
    }

    /// By default, 200 drawers carry one of four query terms each (a quarter
    /// of the estate per term), so the lexical read ranks all of them and the
    /// BM25 cap decides how many survive. Other tests request only their pool.
    private func openEstate(owner: String, drawers: Int = 200) async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let credentials = OwnerCredentials(ownerIdentifier: owner)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: credentials, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: credentials, now: Self.t0)
        guard drawers > 0 else { return (kit, handle) }
        // Match the Rust twin's deterministic provider. These tests exercise
        // lexical caps and explicit scorers, not an untrained RI vocabulary.
        let corpus = try await attachedCorpus(kit, handle, models: [.deterministic])
        for i in 0..<drawers {
            let term = ["ledger", "invoice", "clerk", "audit"][i % 4]
            let content = (["entry", "tag\(i)zz", term] + (0...(i % 40)).map { "w\(i)x\($0)" })
                .joined(separator: " ")
            let drawer = try await kit.capture(handle, CaptureFrame(
                content: content, channel: .typed, room: "recall-effort", latticeAnchor: .udc("000"),
                addedBy: "recall-effort", embeddingModelID: "test-model-v1"), now: Self.t0.addingTimeInterval(TimeInterval(i)))
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        return (kit, handle)
    }

    private func request(_ directive: RerankDirective?) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [], hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 20,
            fallback: .failClosed, queryText: "ledger invoice clerk audit", origin: .internal,
            frontierK: nil, rerankDirective: directive)
    }

    @Test("each level's limits resolve from the setting; the manifest replaces a value; 512 caps")
    func levelLimits() async throws {
        // These assertions read manifest/effort limits without fetching any rows.
        let (kit, handle) = try await openEstate(owner: "effort-limits", drawers: 0)
        for level in CrossEncoderEffort.allCases {
            #expect(await kit.provisionedCrossEncoderLimits(profile: .minilmL6, effort: level, for: handle)
                    == CrossEncoderLimits(effort: level))
        }
        #expect(CrossEncoderLimits(effort: .low) == CrossEncoderLimits(profile: .minilmL6))
        try await kit.provisionCrossEncoderLimits(pool: 40, head: 20, spans: 2, for: handle)
        for level in CrossEncoderEffort.allCases {
            #expect(await kit.provisionedCrossEncoderLimits(profile: .minilmL6, effort: level, for: handle)
                    == CrossEncoderLimits(pool: 40, head: 20, spans: 2))
        }
        try await kit.provisionCrossEncoderLimits(pool: 9_000, head: 600, spans: 7, for: handle)
        #expect(await kit.provisionedCrossEncoderLimits(profile: .minilmL6, effort: .ultra, for: handle)
                == CrossEncoderLimits(pool: 512, head: 512, spans: 3))
    }

    // slow: 200 lexical matches cross the 64/128 caps and pin the unchanged 256/512-cap assertions at all 200 rows.
    @Test("the BM25 list keeps the level's cap of the lexical read")
    func bm25CapInTheFetch() async throws {
        let (kit, handle) = try await openEstate(owner: "effort-bm25")
        for (cap, kept) in [(64, 64), (128, 128), (256, 200), (512, 200)] {
            let fetched = try await kit.planAndFetchUnionBest(
                handle, request(nil), frontierK: 64, bm25ListCap: cap, now: Date(timeIntervalSince1970: 1_800_000_000)).fetched
            #expect(fetched.bm25Hits.count == kept, "cap \(cap)")
        }
    }

    // slow: the complete 150-row high-effort pool supplies its real 100-row scoring head, alongside the medium and low passes.
    @Test("an applied rerank runs the level's limits and reports the level and the pick")
    func appliedReportsTheSetting() async throws {
        // High is the largest applied level here: its complete 150-row pool
        // supplies its 100-row head without the extra 50 unrelated candidates.
        let (kit, handle) = try await openEstate(owner: "effort-apply", drawers: CrossEncoderEffort.high.pool)
        let calls = Calls()
        await kit.registerPairScorer(CountingScorer(calls: calls), for: handle)
        for (level, pick) in [(CrossEncoderEffort.medium, CrossEncoderCandidatePick.score),
                              (.high, .legacy), (.low, .score)] {
            await kit.setRecallSettings(RecallSettings(effort: level, candidatePick: pick))
            let before = await calls.count
            let result = try await kit.recall(handle, request(.apply(reason: "effort")), now: Date(timeIntervalSince1970: 1_800_000_000))
            let report = try #require(result.crossEncoder)
            #expect(report.status == .applied)
            #expect((report.pool, report.head, report.spans) == (level.pool, level.head, level.spans))
            #expect(report.scored == level.head)
            #expect(await calls.count - before == level.head)
            #expect(report.effort == level)
            #expect(report.candidatePick == pick)
            #expect(result.hits.count == 20)
        }
        let bypass = try await kit.recall(handle, request(.bypass(reason: "off")), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(bypass.crossEncoder?.effort == nil)
        #expect(bypass.crossEncoder?.candidatePick == nil)
        // Strict transcript keeps the frozen recipe and records no level.
        await kit.setRecallSettings(RecallSettings(effort: .ultra, candidatePick: .score))
        let strict = try await kit.recall(handle, request(.strictTranscript()), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(strict.crossEncoder?.effort == nil)
    }

    private actor Tags {
        var tags: [String] = []
        func add(_ tag: String) { tags.append(tag) }
    }

    /// Records the drawer tag of every candidate it scores.
    private struct TagScorer: PairScorer {
        let profile: CrossEncoderProfile = .minilmL6
        let tags: Tags
        var backend: String { "tags" }
        func score(query: String, spans: [String]) async throws -> [Float] {
            let tag = spans.lazy.flatMap { $0.split(separator: " ") }
                .first { $0.hasPrefix("tag") && $0.hasSuffix("zz") }.map(String.init) ?? "untagged"
            await tags.add(tag)
            return spans.map { _ in 0 }
        }
    }

    private struct QueryAxis: SpanRerankEncoding {
        var modelID: String { "pool-pick-span" }
        func encodeQuery(_ text: String) async throws -> [Float] { [1, 0, 0, 0] }
    }

    /// One stored span row, on the query's axis, for `target` alone.
    private struct OneSpan: SpanVectorReading {
        let target: String
        func spanVectors(itemIDs: [String], modelID: String) async throws -> [String: [SpanRerankVector]] {
            Dictionary(uniqueKeysWithValues: itemIDs.filter { $0 == target }.map {
                ($0, [SpanRerankVector(index: 0, int8: [127, 0, 0, 0], scale: 1.0 / 127.0, startWord: 0, endWord: 3)])
            })
        }
    }

    /// The legacy pool reads the span lane in the shipping path: a row the
    /// BM25 and dense lanes both rank below 3 but whose span cosine is the
    /// best is in a pool of 3 (rank 1 of every lane). Rust twin:
    /// `the_legacy_pool_reads_the_span_lane_through_the_shipping_path`.
    @Test("the legacy pool reads the span lane through the shipping path")
    func legacyPoolReadsTheSpanLane() async throws {
        // Twelve rows keep three of each query term and candidates beyond
        // lexical rank ten, while the tested rerank pool still contains three.
        let (kit, handle) = try await openEstate(owner: "effort-span-pool", drawers: 12)
        let fetched = try await kit.planAndFetchUnionBest(
            handle, request(nil), frontierK: 80, bm25ListCap: 80, now: Date(timeIntervalSince1970: 1_800_000_000)).fetched
        var denseRank: [String: Int] = [:]
        for (i, hit) in fetched.denseHits.enumerated() { denseRank[hit.id] = i + 1 }
        let target = try #require(fetched.bm25Hits.dropFirst(10).map(\.id).first { (denseRank[$0] ?? .max) > 3 })
        #expect((fetched.lexicalRankByID[target] ?? 0) > 10)
        // The setup the gate depends on: no supply lane ranks the target in
        // its first three, and at most three rows rank first in any lane (so
        // the pool of 3 is every lane's rank 1 with no tie broken by an id).
        #expect((fetched.vectorHits.firstIndex { $0.id == target } ?? .max) >= 3)
        #expect((fetched.locusSlice.firstIndex { $0.id == target } ?? .max) >= 3)
        #expect((fetched.graphHits.firstIndex { $0.id == target } ?? .max) >= 3)
        var firsts = Set([fetched.bm25Hits.first?.id, fetched.denseHits.first?.id, fetched.vectorHits.first?.id,
                          fetched.locusSlice.first?.id, fetched.graphHits.first?.id].compactMap { $0 })
        firsts.insert(target)
        #expect(firsts.count <= 3, "rank-1 rows \(firsts)")
        let tag = try #require(fetched.drawerIndex[target]?.content.split(separator: " ").first { $0.hasPrefix("tag") })
        await kit.registerSpanRerank(QueryAxis(), spanVectors: OneSpan(target: target), head: 30, for: handle)
        let tags = Tags()
        await kit.registerPairScorer(TagScorer(tags: tags), for: handle)
        try await kit.provisionCrossEncoderLimits(pool: 3, head: 3, spans: 3, for: handle)
        await kit.setRecallSettings(RecallSettings(effort: nil, candidatePick: .legacy))
        let result = try await kit.recall(handle, request(.apply(reason: "pool")), now: Date(timeIntervalSince1970: 1_800_000_000))
        #expect(result.crossEncoder?.status == .applied)
        let scored = await tags.tags
        #expect(scored.count == 3)
        #expect(scored.contains(String(tag)), "the span lane's rank-1 row \(tag) must be pooled; scored \(scored)")
    }

    @Test("the summary line prints the effort and the pick only away from low and legacy")
    func summaryLine() {
        let base = CrossEncoderReport(status: .applied, requested: true, reason: nil, profileID: "p",
                                      modelVersion: nil, backend: "b", pool: 50, head: 30, spans: 3,
                                      scored: 30, coldLoad: false, stageMillis: nil)
        #expect(base.with(effort: .low, candidatePick: .legacy).summaryLine == base.summaryLine)
        #expect(base.with(effort: .high, candidatePick: .score).summaryLine
                == "cross_encoder: applied profile=p backend=b effort=high pick=score pool=50 head=30 scored=30")
    }
}

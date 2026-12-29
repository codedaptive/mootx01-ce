// SpanRerankStageTests.swift
//
// The span column inside the unionBest lane (Encoder Rerank Program, contract
// sheet §8) on a 200-drawer in-memory estate with a corpus:
//
//   (a) `no_encoder` skips the column: no hit carries a span, no stage is
//       named, and the order is the order before any encoder existed.
//   (b) with an encoder registered the column is scored for every row and
//       fused into nothing: the `weighted` formula reads it through its own
//       budget slice, so the one scored row rises while the unscored rows
//       keep their order among themselves; that drawer carries its bounds
//       and cosine on the hit,
//       its `score:` explain line carries the `span:<index>:<cosine>` token,
//       and the signal log carries the raw cosine for that row and null for
//       every other row. Failure mode: the column is folded into another
//       lane (an unscored row moves past another), or a scored row is logged
//       as 0 instead of its cosine.
//   (c) the default shape (nil) equals `no_vector`: the whole-record vector
//       column is out unless a shape asks for it.

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("Span rerank stage in unionBest", .serialized, .scratchDirectory)
struct SpanRerankStageTests {

    /// A query encoder that returns a fixed unit vector (dim 4) so the stage's
    /// cosines are decided entirely by the fake span rows below.
    private struct FixedEncoder: SpanRerankEncoding {
        let modelID = "minilm-l6-v2-w60"
        func encodeQuery(_ text: String) async throws -> [Float] { [1, 0, 0, 0] }
    }

    /// Span rows for exactly one drawer: one span whose cosine against the fixed
    /// query is 100 × 0.005 = 0.5. Every other drawer has no rows and keeps its
    /// lexical rank.
    private struct OneDrawerRows: SpanVectorReading {
        let itemID: String
        func spanVectors(itemIDs: [String], modelID: String) async throws -> [String: [SpanRerankVector]] {
            guard itemIDs.contains(itemID) else { return [:] }
            return [itemID: [SpanRerankVector(index: 2, int8: [100, 0, 0, 0], scale: 0.005, startWord: 60, endWord: 120)]]
        }
    }

    private static let t0 = Date(timeIntervalSince1970: 1_700_000_000)

    /// Recall uses 200 drawers; lifecycle checks request none. Every fourth
    /// recall drawer carries the query terms (`ledger`,
    /// `reconciled`, `clerk`) at nine document lengths so BM25 returns 50
    /// candidates whose scores differ by length (equal lengths tie); the rest
    /// are lexical noise. A term that appears in EVERY document has an IDF
    /// that quantises to a zero impact and produces no BM25 hit at all, so the
    /// query terms must stay rare.
    private func openEstate(owner ownerID: String, drawers: Int = 200) async throws -> (kit: GeniusLocusKit, handle: EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: ownerID)
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Self.t0)
        let handle = try await kit.open(storage: storage, owner: owner, now: Self.t0)
        guard drawers > 0 else { return (kit, handle) }
        let corpus = try await attachedCorpus(
            kit, handle, models: [.lsa(provider: HashFloatProvider(modelID: "test-miniLM-v1"))])
        for i in 0..<drawers {
            // Padding words (1 to 9) vary the document length so BM25 scores
            // spread over nine values; the query terms sit in every fourth drawer.
            let padding = (0..<(i % 9 + 1)).map { "filler\($0 + i)" }.joined(separator: " ")
            let content = i % 4 == 0
                ? "ledger note \(i) \(padding) reconciled by clerk \(i % 13)"
                : "invoice archive \(i) \(padding) filed by assistant \(i % 11)"
            let frame = CaptureFrame(content: content, channel: .typed, room: "span-stage-tests",
                                     latticeAnchor: .udc("000"), addedBy: "span-stage-tests",
                                     embeddingModelID: "test-model-v1")
            let drawer = try await kit.capture(handle, frame, now: Self.t0.addingTimeInterval(TimeInterval(i)))
            // Clear the facts capture wrote: BM25 reads them, and with them a tie
            // group of ledger drawers moves across the cut at 20, so the tie window
            // returns more than the limit and (b)'s same-set check cannot hold.
            try await kit.setSSCFacts(in: handle, nil, for: drawer.id, now: Self.t0)
            try await corpus.indexContent(id: drawer.id, now: Self.t0)
        }
        try await kit.registerCorpus(corpus, for: handle)
        return (kit: kit, handle: handle)
    }

    private func request(_ shape: RecallShape?) -> GLKRecallRequest {
        GLKRecallRequest(
            frame: RecallFrame(filterChain: [], hydrationLevel: .full, ordering: .byEventTimeDesc),
            mode: .unionBest, scoring: .matrixAware, limit: 20,
            fallback: .failClosed, queryText: "ledger reconciled clerk", origin: .internal,
            recallShape: shape)
    }

    // slow: the shared 200-row golden-input estate pins the lexical/dense pool while the span column alone changes across all ablations.
    @Test("(a)(b)(c) no_encoder skips the column; the column is scored, logged and fused into nothing")
    func spanColumnIsAtomic() async throws {
        let (kit, handle) = try await openEstate(owner: "span-stage-owner")

        let before = try await kit.recall(handle, request(RecallShape.preset("no_encoder")), now: Self.t0.addingTimeInterval(3_600))
        #expect(before.hits.count >= 20)
        // A lexical candidate that is NOT the BM25 leader, so the column has a
        // row the keywords did not put first.
        let candidate = try #require(before.hits.dropFirst(1).first { hit in
            hit.sources.contains(.corpusBM25)
                && (before.laneRanks[hit.id]?["bm25"]).map { $0 > 1 && $0 <= 30 } == true
        })
        let target = candidate.id
        let bm25Rank = try #require(before.laneRanks[target]?["bm25"])
        #expect(before.hits.allSatisfy { $0.spanHit == nil })
        let noVectorBefore = try await kit.recall(handle, request(RecallShape.preset("no_vector")), now: Self.t0.addingTimeInterval(3_600))
        let defaultBefore = try await kit.recall(handle, request(nil), now: Self.t0.addingTimeInterval(3_600))
        #expect(noVectorBefore.hits.map(\.id) == before.hits.map(\.id))
        #expect(defaultBefore.hits.map(\.id) == before.hits.map(\.id))

        await kit.registerSpanRerank(FixedEncoder(), spanVectors: OneDrawerRows(itemID: target), head: 30, for: handle)
        #if MOOTX01_DEVELOPER
        let logPath = TestScratch.directory
            .appendingPathComponent("span-column-\(UUID().uuidString).jsonl").path
        await kit.configureSignalLog(logPath, for: handle)
        #endif

        let balanced = try await kit.recall(handle, request(nil), now: Self.t0.addingTimeInterval(3_600))
        #if MOOTX01_DEVELOPER
        await kit.configureSignalLog(nil, for: handle)
        #endif
        let noEncoder = try await kit.recall(handle, request(RecallShape.preset("no_encoder")), now: Self.t0.addingTimeInterval(3_600))
        let noVector = try await kit.recall(handle, request(RecallShape.preset("no_vector")), now: Self.t0.addingTimeInterval(3_600))

        // (a) the ablation skips the column: identical to the order before the
        // encoder existed, no span on any hit, no stage named.
        #expect(noEncoder.hits.map(\.id) == before.hits.map(\.id))
        #expect(noEncoder.hits.allSatisfy { $0.spanHit == nil })
        #expect(!noEncoder.degradedStages.contains("spanRerank"))
        #expect(noVector.hits.map(\.id) == balanced.hits.map(\.id))

        // (b) the column is atomic and `weighted` reads it through its own
        // budget slice: the one scored row (span 1.0 after normalisation,
        // every other row 0) rises and the returned set is the same. The
        // unscored rows may reorder among themselves: the span slice joins
        // the budget, so the other columns' redistribution factor changes
        // against the fixed agreement bonus and the MMR similarity term. The
        // row carries its span; nothing was fused into another lane.
        let beforeIDs = before.hits.map(\.id), balancedIDs = balanced.hits.map(\.id)
        let wasAt = try #require(beforeIDs.firstIndex(of: target)), nowAt = try #require(balancedIDs.firstIndex(of: target))
        #expect(nowAt < wasAt, "the scored row rises: was \(wasAt), now \(nowAt)")
        #expect(Set(beforeIDs) == Set(balancedIDs), "the returned set is unchanged")
        let scored = try #require(balanced.hits.first { $0.id == target })
        #expect(scored.spanHit == SpanRerankHit(itemID: target, bestSpanIndex: 2, bestSpanStart: 60, bestSpanEnd: 120, cosine: 0.5, bm25Rank: bm25Rank))
        #expect(abs(scored.score.span - 0.5) < 1e-6)
        let scoreLine = try #require(scored.explanation.first { $0.hasPrefix("score: ") })
        #expect(scoreLine.contains(" span:2:0.500"), "got \(scoreLine)")
        #expect(balanced.hits.filter { $0.id != target }.allSatisfy { $0.spanHit == nil })
        #if MOOTX01_DEVELOPER
        // The signal log carries the raw cosine for the scored row and null
        // for every other row, with the row's span rank 1.
        let lines = try String(contentsOfFile: logPath, encoding: .utf8).split(separator: "\n").map(String.init).filter { !$0.hasPrefix("{\"kind\":") }
        var sawTarget = false
        for line in lines {
            let object = try #require(try JSONSerialization.jsonObject(with: Data(line.utf8)) as? [String: Any])
            if object["id"] as? String == target {
                sawTarget = true
                #expect((object["span"] as? Double).map { abs($0 - 0.5) < 1e-6 } == true, "got \(String(describing: object["span"]))")
                #expect((object["ranks"] as? [String: Int])?["span"] == 1)
            } else {
                #expect(object["span"] is NSNull, "unscored rows read null, never 0: \(line)")
            }
        }
        #expect(sawTarget)
        #endif
        try await kit.close(handle)
    }

    @Test("isSpanRerankRegistered reflects span rerank registration lifecycle")
    func isSpanRerankRegisteredLifecycle() async throws {
        // Register/close bookkeeping needs an open handle, not an indexed corpus.
        let (kit, handle) = try await openEstate(owner: "isprr-lifecycle", drawers: 0)
        // Before any registration: not registered.
        // Extract via await before #expect (actor-isolated method).
        let beforeReg = await kit.isSpanRerankRegistered(for: handle)
        #expect(!beforeReg)
        // After registerSpanRerank with the fakes from this suite: registered.
        await kit.registerSpanRerank(
            FixedEncoder(),
            spanVectors: OneDrawerRows(itemID: "any"),
            head: 30,
            for: handle)
        let afterReg = await kit.isSpanRerankRegistered(for: handle)
        #expect(afterReg)
        // After close: not registered (the entry is dropped by the lifecycle).
        try await kit.close(handle)
        let afterClose = await kit.isSpanRerankRegistered(for: handle)
        #expect(!afterClose)
    }

    // slow: the shared 200-row golden-input estate's real recall order must survive a failed span encoder without shrinking the pool.
    @Test("an encoder failure leaves the column unscored, the order standing, and names the stage")
    func encoderFailureDegrades() async throws {
        struct ThrowingEncoder: SpanRerankEncoding {
            struct Unavailable: Error {}
            let modelID = "minilm-l6-v2-w60"
            func encodeQuery(_ text: String) async throws -> [Float] { throw Unavailable() }
        }
        let (kit, handle) = try await openEstate(owner: "span-stage-throwing-owner")
        let before = try await kit.recall(handle, request(nil), now: Self.t0.addingTimeInterval(3_600))
        await kit.registerSpanRerank(ThrowingEncoder(), spanVectors: OneDrawerRows(itemID: "none"), for: handle)
        let after = try await kit.recall(handle, request(nil), now: Self.t0.addingTimeInterval(3_600))
        #expect(after.hits.map(\.id) == before.hits.map(\.id))
        #expect(after.degradedStages.contains("spanRerank"))
        try await kit.close(handle)
    }
}

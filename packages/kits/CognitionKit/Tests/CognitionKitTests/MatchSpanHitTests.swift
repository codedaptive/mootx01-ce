// Over 150 lines: one suite's tests; the small-files rule starts a new test file past 300 lines.

import ContextDistillLib
import Foundation
import Testing
@testable import GeniusLocusKit
import LocusKit
@testable import CognitionKit
import CognitionKitTestSupport

private actor TemporalHitSequence {
    private var calls = 0
    let pool: [RecallHit]
    let dated: [RecallHit]

    init(pool: [RecallHit], dated: [RecallHit]) {
        self.pool = pool
        self.dated = dated
    }

    func next() -> [RecallHit] {
        calls += 1
        return calls == 1 ? pool : dated
    }
}

@Suite("Match span evidence")
struct MatchSpanHitTests {
    private static let now = Date(timeIntervalSince1970: 1_700_000_000)
    private static let a = makeTestDrawer(id: "00000000-0000-4000-8000-00000000000A",
                                          content: "reactor alpha schedule", parentNodeId: "node", filedAt: now)
    private static let b = makeTestDrawer(id: "00000000-0000-4000-8000-00000000000B",
                                          content: "reactor beta schedule", parentNodeId: "node", filedAt: now)
    private static let c = makeTestDrawer(id: "00000000-0000-4000-8000-00000000000C",
                                          content: "reactor gamma schedule", parentNodeId: "node", filedAt: now)
    private static let spanA = SpanRerankHit(itemID: "00000000-0000-4000-8000-00000000000A",
        bestSpanIndex: 1, bestSpanStart: 2, bestSpanEnd: 5, cosine: 0.8, bm25Rank: 1, contentVersion: "v1")
    private static let spanB = SpanRerankHit(itemID: "00000000-0000-4000-8000-00000000000B",
        bestSpanIndex: 2, bestSpanStart: 7, bestSpanEnd: 11, cosine: 0.6, bm25Rank: 2, contentVersion: "v2")

    private func hit(_ drawer: Drawer, span: SpanRerankHit?, score: Float = 1) -> RecallHit {
        RecallHit(id: drawer.id, drawer: drawer, sources: [], score: .locus(score),
                  explanation: [], spanHit: span)
    }

    private func reads() async -> RecipeEstateReadsFake {
        let reads = RecipeEstateReadsFake()
        let hits = [hit(Self.a, span: Self.spanA), hit(Self.b, span: Self.spanB, score: 0.8),
                    hit(Self.c, span: nil, score: 0.6)]
        await reads.scriptRecallRequest { _, request in makeRecallResult(request: request, hits: hits) }
        await reads.scriptResolveNodeNames { _, _ in ["node": (wing: "ops", room: "ledger")] }
        await reads.scriptProvisionedRecallTuning { _ in .default }
        await reads.scriptHydrate { _, ids in
            Dictionary(uniqueKeysWithValues: [Self.a, Self.b, Self.c].filter { ids.contains($0.id) }
                .map { ($0.id, $0.content) })
        }
        return reads
    }

    @Test func preciseProjectionPreservesSpansAndNil() throws {
        let hits = [hit(Self.a, span: Self.spanA), hit(Self.b, span: Self.spanB), hit(Self.c, span: nil)]
        let rows = RoomNameResolution.preciseMatches(hits: hits, nodeNames: [:])
        #expect(try #require(rows.first { $0.id == Self.a.id }).spanHit == Self.spanA)
        #expect(try #require(rows.first { $0.id == Self.b.id }).spanHit == Self.spanB)
        #expect(try #require(rows.first { $0.id == Self.c.id }).spanHit == nil)
    }

    @Test func withheldRowHasNoSpan() throws {
        let withheld = RecallHit(id: Self.a.id, drawer: nil, sources: [], score: .locus(1),
                                 explanation: [], spanHit: Self.spanA)
        let rows = RoomNameResolution.preciseMatches(hits: [withheld], nodeNames: [:])
        let row = try #require(rows.first { $0.id == Self.a.id })
        #expect(row.spanHit == nil)
    }

    @Test func preciseWithheldRowHasNoSpan() async throws {
        let reads = await reads()
        let withheld = RecallHit(id: Self.a.id, drawer: nil, sources: [], score: .locus(1),
                                 explanation: [], spanHit: Self.spanA)
        await reads.scriptRecallRequest { _, request in makeRecallResult(request: request, hits: [withheld]) }
        await reads.scriptHydrate { _, _ in [:] }
        let rows = try await PreciseRecall.run(reads: reads, handle: makeTestHandle(), query: "reactor",
                                               filter: .unconfirmed, limit: 10, pool: 30, now: Self.now)
        let row = try #require(rows.first { $0.id == Self.a.id })
        #expect(row.spanHit == nil)
        #expect((await reads.calls).filter { $0.hasPrefix("recall(request)") && $0.hasSuffix(" now: 1700000000.0") }.count == 1,
                "the coarse grab runs at the caller's instant")
    }

    @Test func signalProjectionHasNoSpan() throws {
        let signal = SignalSelector(kind: .dense, model: "lsa", scope: .estate)
        let result = SignalReadResult(items: [SignalReadItem(id: Self.a.id, room: "node", content: "one", score: 0.8)],
            readReceipt: SignalReadReceipt(requestedSignal: signal, scope: .estate, availability: "available"))
        let rows = RoomNameResolution.signalMatches(result, nodeNames: [:])
        #expect(try #require(rows.first).spanHit == nil)
    }

    @Test func preciseRecallMatchesSpansByID() async throws {
        let rows = try await PreciseRecall.run(reads: reads(), handle: makeTestHandle(), query: "reactor",
            filter: .unconfirmed, limit: 10, pool: 30, now: Self.now)
        #expect(try #require(rows.first { $0.id == Self.a.id }).spanHit == Self.spanA)
        #expect(try #require(rows.first { $0.id == Self.b.id }).spanHit == Self.spanB)
        #expect(try #require(rows.first { $0.id == Self.c.id }).spanHit == nil)
    }

    @Test func shapedBalancedPreservesSpans() async throws {
        let out = try await ShapedRecall().run(input: .init(query: "reactor", preset: "balanced",
            filter: .unconfirmed, limit: 10, now: Self.now), estate: makeTestHandle(), reads: reads(), kit: GeniusLocusKit())
        #expect(try #require(out.matches.first { $0.id == Self.a.id }).spanHit == Self.spanA)
        #expect(try #require(out.matches.first { $0.id == Self.b.id }).spanHit == Self.spanB)
    }

    @Test func shapedSignalHasNoSpan() async throws {
        let reads = await reads()
        await reads.scriptQuerySignal { _, request in
            SignalReadResult(items: [SignalReadItem(id: Self.a.id, room: "node", content: "one", score: 0.8)],
                readReceipt: SignalReadReceipt(requestedSignal: request.signal, scope: .estate, availability: "available"))
        }
        let out = try await ShapedRecall().runReading(input: .init(query: "reactor",
            signal: .init(kind: .dense, model: "lsa", scope: .estate), mode: "only",
            filter: .unconfirmed, limit: 10, now: Self.now), estate: makeTestHandle(), reads: reads)
        #expect(try #require(out.matches.first).spanHit == nil)
    }

    @Test func shapedSessionHybridUsesPageSpans() async throws {
        var shaped = ShapedRecall()
        shaped.hybridRecallHook = { _, _, _, _, _, _, _ in
            makeRecallStream(rows: [Self.b, Self.a, Self.c], pageSize: 1,
                             spanHits: [Self.a.id: Self.spanA, Self.b.id: Self.spanB])
        }
        let out = try await shaped.run(input: .init(query: "reactor", preset: "session_hybrid",
            filter: .unconfirmed, limit: 10, now: Self.now), estate: makeTestHandle(), reads: reads(), kit: GeniusLocusKit())
        #expect(try #require(out.matches.first { $0.id == Self.a.id }).spanHit == Self.spanA)
        #expect(try #require(out.matches.first { $0.id == Self.b.id }).spanHit == Self.spanB)
        #expect(try #require(out.matches.first { $0.id == Self.c.id }).spanHit == nil)
    }

    @Test func shapedAssistedCopiesBaseSpans() async throws {
        let reads = await reads()
        await reads.scriptQuerySignal { _, request in
            SignalReadResult(items: [], readReceipt: SignalReadReceipt(requestedSignal: request.signal,
                scope: request.signal.scope, availability: "available"))
        }
        let out = try await ShapedRecall().runAssisted(query: "reactor", preset: "routed", scope: .estate,
            filter: .unconfirmed, limit: 10, now: Self.now, estate: makeTestHandle(), reads: reads)
        #expect(try #require(out.output.matches.first { $0.id == Self.a.id }).spanHit == Self.spanA)
        #expect(try #require(out.output.matches.first { $0.id == Self.b.id }).spanHit == Self.spanB)
    }

    @Test func temporalMatchesSpansByID() async throws {
        let out = try await TemporalRecall.run(reads: reads(), handle: makeTestHandle(), query: "reactor",
                                               filter: .unconfirmed, limit: 10, now: Self.now)
        #expect(try #require(out.matches.first { $0.id == Self.a.id }).spanHit == Self.spanA)
        #expect(try #require(out.matches.first { $0.id == Self.b.id }).spanHit == Self.spanB)
        #expect(try #require(out.matches.first { $0.id == Self.c.id }).spanHit == nil)
    }

    @Test func temporalDatedGrabKeepsFirstHitSpan() async throws {
        let reads = await reads()
        let laterSpan = SpanRerankHit(itemID: Self.a.id, bestSpanIndex: 9, bestSpanStart: 20,
                                      bestSpanEnd: 24, cosine: 0.3, bm25Rank: 3, contentVersion: "later")
        let sequence = TemporalHitSequence(
            pool: [hit(Self.a, span: Self.spanA)],
            dated: [hit(Self.a, span: laterSpan), hit(Self.b, span: Self.spanB)])
        await reads.scriptRecallRequest { _, request in
            makeRecallResult(request: request, hits: await sequence.next())
        }
        let out = try await TemporalRecall.run(reads: reads, handle: makeTestHandle(), query: "reactor",
            filter: .unconfirmed, limit: 10, from: "2023-11-14", to: "2023-11-14", grab: .dated, now: Self.now)
        #expect(try #require(out.matches.first { $0.id == Self.a.id }).spanHit == Self.spanA)
        #expect(try #require(out.matches.first { $0.id == Self.b.id }).spanHit == Self.spanB)
        #expect((await reads.calls).filter { $0.hasPrefix("recall(request)") && $0.hasSuffix(" now: 1700000000.0") }.count == 2,
                "the pool grab and the dated grab both run at the caller's instant")
    }

    @Test func temporalDatedGrabFillsPoolHitWithoutSpan() async throws {
        let reads = await reads()
        let sequence = TemporalHitSequence(
            pool: [hit(Self.a, span: nil)], dated: [hit(Self.a, span: Self.spanA)])
        await reads.scriptRecallRequest { _, request in
            makeRecallResult(request: request, hits: await sequence.next())
        }
        let out = try await TemporalRecall.run(reads: reads, handle: makeTestHandle(), query: "reactor",
            filter: .unconfirmed, limit: 10, from: "2023-11-14", to: "2023-11-14", grab: .dated, now: Self.now)
        let row = try #require(out.matches.first { $0.id == Self.a.id })
        #expect(row.spanHit == Self.spanA)
    }

    @Test func connectedAnchorAndWalkOnlySpans() async throws {
        let reads = await reads()
        await reads.scriptRecallRequest { _, request in
            makeRecallResult(request: request, hits: [hit(Self.a, span: Self.spanA), hit(Self.b, span: Self.spanB)])
        }
        let tunnels = makeTestTunnels([(Self.a.id, Self.b.id), (Self.b.id, Self.c.id)], wing: "ops")
        await reads.scriptRecallTunnels { _, _, _ in tunnels }
        await reads.scriptRecallAssociations { _ in [] }
        await reads.scriptHydrateMatchingFrame { _, ids, _, level in
            fakeHydrated([Self.a, Self.b, Self.c].filter { ids.contains($0.id) }, level)
        }
        let rows = try await ConnectedRecall.run(reads: reads, handle: makeTestHandle(), query: "reactor",
                                                 wing: "ops", filter: .unconfirmed, limit: 10, now: Self.now)
        let anchor = try #require(rows.first { $0.id == Self.a.id })
        #expect(anchor.source == "anchor" || anchor.source == "both")
        #expect(anchor.spanHit == Self.spanA)
        let walk = try #require(rows.first { $0.id == Self.c.id })
        #expect(walk.source == "walk")
        #expect(walk.spanHit == nil)
        #expect((await reads.calls).filter { $0.hasPrefix("recall(request)") && $0.hasSuffix(" now: 1700000000.0") }.count == 1,
                "the anchor recall runs at the caller's instant")
    }

    @Test func scopedMatchesSpansByID() async throws {
        let reads = await reads()
        await reads.scriptFactsNearest { _, _, _ in [] }
        await reads.scriptFactsMatchingText { _, _, _ in [] }
        await reads.scriptMemoriesForFacts { _, _, _ in [:] }
        await reads.scriptActiveTunnels { _, _, _, _ in [] }
        let rows = try await ScopedRecall.run(reads: reads, handle: makeTestHandle(), cue: "reactor", query: "reactor",
                                               filter: .unconfirmed, wing: "", limit: 10, now: Self.now)
        #expect(try #require(rows.first { $0.id == Self.a.id }).spanHit == Self.spanA)
        #expect(try #require(rows.first { $0.id == Self.b.id }).spanHit == Self.spanB)
    }

    @Test func distilledDefaultPreservesSpans() async throws {
        let out = try await DistilledRecall().run(input: .init(query: "reactor",
            referenceExpansionLimits: .init(maxBytes: 8_388_608, maxRatio: 64), now: Self.now),
            estate: makeTestHandle(), reads: reads())
        #expect(try #require(out.matches.first { $0.id == Self.a.id }).spanHit == Self.spanA)
        #expect(try #require(out.matches.first { $0.id == Self.b.id }).spanHit == Self.spanB)
    }

    @Test func distilledLearnedFallbackPreservesSpans() async throws {
        let out = try await DistilledRecall().run(input: .init(query: "reactor",
            referenceExpansionLimits: .init(maxBytes: 8_388_608, maxRatio: 64), now: Self.now,
            compressionStrategy: .learnedPreferred), estate: makeTestHandle(), reads: reads())
        #expect(try #require(out.matches.first { $0.id == Self.a.id }).spanHit == Self.spanA)
        #expect(try #require(out.matches.first { $0.id == Self.b.id }).spanHit == Self.spanB)
    }

    @Test func walkStageOneCopiesSpan() async throws {
        var shaped = ShapedRecall()
        shaped.hybridRecallHook = { _, _, _, _, _, _, _ in
            makeRecallStream(rows: [Self.a], spanHits: [Self.a.id: Self.spanA])
        }
        let out = try await WalkRecall.run(reads: reads(), kit: GeniusLocusKit(), shaped: shaped,
            handle: makeTestHandle(), query: "reactor", filter: .unconfirmed, limit: 10, now: Self.now)
        #expect(out.stage == .stage1SessionHybrid)
        #expect(try #require(out.matches.first { $0.id == Self.a.id }).spanHit == Self.spanA)
    }

    @Test func walkStageTwoCopiesSpan() async throws {
        var shaped = ShapedRecall()
        shaped.hybridRecallHook = { _, _, _, _, _, _, _ in makeRecallStream(rows: []) }
        let out = try await WalkRecall.run(reads: reads(), kit: GeniusLocusKit(), shaped: shaped,
            handle: makeTestHandle(), query: "reactor", filter: .unconfirmed, limit: 10, now: Self.now)
        #expect(out.stage == .stage2PreciseHamming)
        #expect(try #require(out.matches.first { $0.id == Self.a.id }).spanHit == Self.spanA)
        #expect(try #require(out.matches.first { $0.id == Self.b.id }).spanHit == Self.spanB)
    }
}

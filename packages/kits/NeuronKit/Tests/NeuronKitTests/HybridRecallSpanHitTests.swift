import Foundation
import Testing
import LocusKit
import struct NeuronKit.RecallStream
@testable import GeniusLocusKit
@testable import NeuronKit

private typealias HybridPage = RecallStream.Page
private let spanNow = Date(timeIntervalSince1970: 1_700_000_000)

private func spanDrawer(_ id: String, _ content: String) -> LocusKit.Drawer {
    LocusKit.Drawer(id: id, content: content, parentNodeId: "room", addedBy: "test",
                    filedAt: spanNow, embeddingModelID: "test-model")
}

private func scoredHit(
    _ drawer: LocusKit.Drawer, sources: Set<RecallEvidencePath>, span: SpanRerankHit?
) -> RecallHit {
    RecallHit(id: drawer.id, drawer: drawer, sources: sources, score: .locus(1),
              explanation: [], spanHit: span)
}

private struct UnexpectedScoredRead: Error {}

private func recallPages(
    frameRows: [LocusKit.Drawer], hits: [RecallHit], pageSize: Int = 50, useScoredLane: Bool = true
) async throws -> [HybridPage] {
    let frame = LocusKit.RecallFrame(filterChain: [.currentlyBelieve], limit: 50)
    let source = HybridRecallSource(
        estateUUID: UUID(),
        provisionedRecallTuning: { .default },
        provisionedPreference: { $0.defaultValue },
        recallFrame: { _ in frameRows },
        recallScored: { request in
            guard useScoredLane else { throw UnexpectedScoredRead() }
            return GLKRecallResult(
                request: request,
                plan: RecallPlan(effectiveMode: request.mode, frontierK: 64, weights: .uniform),
                unionProfile: nil, hits: hits, degradedStages: [], laneRanks: [:],
                queryLatticeAnchor: nil, crossEncoder: nil)
        })
    let stream = try await hybridRecall(
        frame, source: source, now: spanNow, tuning: RecallFrameTuning(pageSize: pageSize),
        scoredLane: useScoredLane ? ScoredLane(frame: frame, queryText: "query", traceLimit: 50) : nil)
    var pages: [HybridPage] = []
    for await page in stream { pages.append(page) }
    return pages
}

@Suite("HybridRecallSpanHit")
struct HybridRecallSpanHitTests {
    @Test func scoredSpanAndFrameOnlyRow() async throws {
        let scored = spanDrawer("scored", "amber cedar orchard")
        let frameOnly = spanDrawer("frame", "violet ocean meadow")
        let span = SpanRerankHit(itemID: "scored", bestSpanIndex: 2, bestSpanStart: 1,
                                 bestSpanEnd: 3, cosine: 0.75, bm25Rank: 4, contentVersion: "v1")
        let pages = try await recallPages(frameRows: [frameOnly], hits: [
            scoredHit(scored, sources: [.corpusBM25], span: span)
        ])
        let page = try #require(pages.first)
        #expect(Set(page.rows.map(\.id)) == Set(["scored", "frame"]))
        #expect(page.spanHit(for: scored) == SpanRerankHit(
            itemID: "scored", bestSpanIndex: 2, bestSpanStart: 1, bestSpanEnd: 3,
            cosine: 0.75, bm25Rank: 4, contentVersion: "v1"))
        #expect(page.spanHit(for: frameOnly) == nil)
    }

    @Test func evidenceHitWithoutSpanReturnsNil() async throws {
        let row = spanDrawer("empty", "whale quartz cinnamon")
        let pages = try await recallPages(frameRows: [], hits: [
            scoredHit(row, sources: [.corpusBM25], span: nil)
        ])
        let page = try #require(pages.first)
        #expect(page.rows.map(\.id) == ["empty"])
        #expect(page.spanHit(for: row) == nil)
    }

    @Test func bitmapOnlySpanIsDroppedEvenWhenFrameReturnsRow() async throws {
        let row = spanDrawer("bitmap", "copper river atlas")
        let span = SpanRerankHit(itemID: "bitmap", bestSpanIndex: 0, bestSpanStart: 0,
                                 bestSpanEnd: 2, cosine: 0.5, bm25Rank: 1, contentVersion: "v2")
        let pages = try await recallPages(frameRows: [row], hits: [
            scoredHit(row, sources: [.locusBitmap], span: span)
        ])
        let page = try #require(pages.first)
        #expect(page.rows.map(\.id) == ["bitmap"])
        #expect(page.spanHit(for: row) == nil)
    }

    @Test func spansFollowRowsAcrossSingleRowPages() async throws {
        let first = spanDrawer("first", "amber cedar orchard")
        let target = spanDrawer("target", "violet ocean meadow")
        let last = spanDrawer("last", "quartz copper river")
        let span = SpanRerankHit(itemID: "target", bestSpanIndex: 3, bestSpanStart: 2,
                                 bestSpanEnd: 5, cosine: 0.875, bm25Rank: 2, contentVersion: "v3")
        let pages = try await recallPages(frameRows: [last], hits: [
            scoredHit(first, sources: [.corpusBM25], span: nil),
            scoredHit(target, sources: [.corpusBM25], span: span)
        ], pageSize: 1)
        #expect(pages.count == 3)
        #expect(Set(pages.flatMap { $0.rows.map(\.id) }) == Set(["first", "target", "last"]))
        for page in pages {
            let row = try #require(page.rows.first)
            #expect(page.rows.count == 1)
            if row.id == "target" {
                #expect(page.spanHit(for: row) == SpanRerankHit(
                    itemID: "target", bestSpanIndex: 3, bestSpanStart: 2, bestSpanEnd: 5,
                    cosine: 0.875, bm25Rank: 2, contentVersion: "v3"))
            } else {
                #expect(page.spanHit(for: row) == nil)
                #expect(page.spanHit(for: target) == nil)
            }
        }
    }

    @Test func noScoredLaneHasNoSpansOnAnyPage() async throws {
        let rows = [spanDrawer("one", "amber cedar orchard"),
                    spanDrawer("two", "violet ocean meadow"),
                    spanDrawer("three", "quartz copper river")]
        let pages = try await recallPages(frameRows: rows, hits: [], pageSize: 1, useScoredLane: false)
        #expect(pages.count == 3)
        #expect(Set(pages.flatMap { $0.rows.map(\.id) }) == Set(["one", "two", "three"]))
        for page in pages {
            for row in page.rows { #expect(page.spanHit(for: row) == nil) }
        }
    }

    @Test func pageDefaultAndEqualityIncludeSpans() {
        let row = spanDrawer("equal", "cedar quartz meadow")
        let without = HybridPage(rows: [row], pageIndex: 0, isLast: true)
        let with = HybridPage(rows: [row], pageIndex: 0, isLast: true, spanHits: [
            "equal": SpanRerankHit(itemID: "equal", bestSpanIndex: 1, bestSpanStart: 0,
                                   bestSpanEnd: 2, cosine: 0.625, bm25Rank: 3, contentVersion: "v4")
        ])
        #expect(without.spanHit(for: row) == nil)
        #expect(without != with)
    }

    @Test(arguments: [RecallEvidencePath.corpusBM25, .vectorHamming, .vectorDense])
    func eachScoringEvidencePathAdmitsSpan(path: RecallEvidencePath) async throws {
        let row = spanDrawer("evidence", "lantern plum glacier")
        let span = SpanRerankHit(itemID: "evidence", bestSpanIndex: 1, bestSpanStart: 0,
                                 bestSpanEnd: 2, cosine: 0.5, bm25Rank: 2, contentVersion: "v5")
        let pages = try await recallPages(frameRows: [], hits: [scoredHit(row, sources: [path], span: span)])
        let page = try #require(pages.first)
        #expect(page.rows.map(\.id) == ["evidence"])
        #expect(page.spanHit(for: row) == SpanRerankHit(
            itemID: "evidence", bestSpanIndex: 1, bestSpanStart: 0, bestSpanEnd: 2,
            cosine: 0.5, bm25Rank: 2, contentVersion: "v5"))
    }

    @Test func duplicateScoredHitDoesNotOverwriteFirstSpan() async throws {
        let row = spanDrawer("duplicate", "birch silver horizon")
        let first = SpanRerankHit(itemID: "duplicate", bestSpanIndex: 1, bestSpanStart: 0,
                                  bestSpanEnd: 2, cosine: 0.5, bm25Rank: 1, contentVersion: "first")
        let second = SpanRerankHit(itemID: "duplicate", bestSpanIndex: 2, bestSpanStart: 1,
                                   bestSpanEnd: 3, cosine: 0.75, bm25Rank: 2, contentVersion: "second")
        let pages = try await recallPages(frameRows: [], hits: [
            scoredHit(row, sources: [.corpusBM25], span: first),
            scoredHit(row, sources: [.vectorDense], span: second)
        ])
        let page = try #require(pages.first)
        #expect(page.rows.map(\.id) == ["duplicate"])
        #expect(page.spanHit(for: row) == SpanRerankHit(
            itemID: "duplicate", bestSpanIndex: 1, bestSpanStart: 0, bestSpanEnd: 2,
            cosine: 0.5, bm25Rank: 1, contentVersion: "first"))
    }
}

import Foundation
import LocusKit
import Testing
@testable import GeniusLocusKit

@Suite("Span text accessor")
struct SpanTextTests {
    private struct Fixture: Decodable {
        struct Case: Decodable {
            let name: String
            let content: String
            let start: Int
            let end: Int
            let contentVersion: String
            let expected: String?
        }
        let cases: [Case]
    }

    private func drawer() -> LocusKit.Drawer {
        Drawer(
            id: "item", content: "the cafe\u{0301} opens", parentNodeId: "wing",
            addedBy: "test", filedAt: Date(timeIntervalSince1970: 0),
            embeddingModelID: "model"
        )
    }

    private func span(start: Int = 1, end: Int = 2, version: String = "da51c7adcff748df") -> SpanRerankHit {
        SpanRerankHit(
            itemID: "item", bestSpanIndex: 0, bestSpanStart: start, bestSpanEnd: end,
            cosine: 1, bm25Rank: 1, contentVersion: version
        )
    }

    private func hit(drawer: LocusKit.Drawer?, span: SpanRerankHit?) -> RecallHit {
        RecallHit(
            id: "item", drawer: drawer, sources: [.locusBitmap],
            score: RecallScoreVector(
                locus: 0, bm25: 0, vector: 0, fieldFit: 0, coOccurrence: 0,
                temporal: 0, graph: 0, preference: 0, redundancyPenalty: 0, final: 0, dense: 0
            ),
            explanation: [], spanHit: span
        )
    }

    @Test("shared span text vectors")
    func sharedVectors() throws {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Fixtures/span_text_vectors.json")
        let fixture = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: url))
        for vector in fixture.cases {
            let actual = SpanText.cut(
                content: vector.content, startWord: vector.start, endWord: vector.end,
                contentVersion: vector.contentVersion
            )
            #expect(actual.map { Array($0.utf8) } == vector.expected.map { Array($0.utf8) }, "\(vector.name)")
        }
    }

    @Test("accessor returns the hydrated drawer's decomposed span")
    func accessorReturnsSpan() {
        let actual = hit(drawer: drawer(), span: span()).spanText()
        #expect(actual.map { Array($0.utf8) } == Array("cafe\u{0301}".utf8))
    }

    @Test("accessor rejects an out-of-bounds span")
    func accessorRejectsOutOfBounds() {
        #expect(hit(drawer: drawer(), span: span(end: 4)).spanText() == nil)
    }

    @Test("accessor rejects a stale content version")
    func accessorRejectsStaleVersion() {
        #expect(hit(drawer: drawer(), span: span(version: "629255bff90c4214")).spanText() == nil)
    }

    @Test("accessor returns nil without a drawer")
    func accessorWithoutDrawer() {
        #expect(hit(drawer: nil, span: span()).spanText() == nil)
    }

    @Test("accessor returns nil without a span hit")
    func accessorWithoutSpan() {
        #expect(hit(drawer: drawer(), span: nil).spanText() == nil)
    }

    @Test("accessor rejects a negative start")
    func accessorRejectsNegativeStart() {
        #expect(hit(drawer: drawer(), span: span(start: -1)).spanText() == nil)
    }

    @Test("span stage carries the row content version")
    func stageCarriesContentVersion() {
        let hits = SpanRerankStage.score(
            head: [SpanRerankInput(itemID: "item", bm25Rank: 1)],
            queryVector: [1],
            rows: ["item": [SpanRerankVector(
                index: 0, int8: [1], scale: 1, startWord: 1, endWord: 2, contentVersion: "abc"
            )]]
        )
        #expect(hits.first?.contentVersion == "abc")
    }
}

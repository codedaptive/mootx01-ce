import Foundation
import GeniusLocusKit
import LocusKit
import Testing
@testable import AriaMCP

@Suite struct SpanTextRowTests {
    private let words = (0..<70).map { "w\($0)" }.joined(separator: " ")

    private func drawer(_ content: String, raw: Int64 = 0) -> Drawer {
        Drawer(content: content, parentNodeId: "room", addedBy: "test",
               filedAt: Date(timeIntervalSince1970: 0), embeddingModelID: "test",
               provenance: raw << 30, subject: "subject")
    }

    private func hit(_ content: String, start: Int, end: Int, version: String? = nil) -> SpanRerankHit {
        SpanRerankHit(itemID: "id-1", bestSpanIndex: 0, bestSpanStart: start,
                      bestSpanEnd: end, cosine: 0.5, bm25Rank: 1,
                      contentVersion: version ?? SpanContentVersion.fnv1a64(content))
    }

    @Test func spanTextCapsAtSixtyWords() {
        let result = AriaV2SpanText.rowText(drawer: drawer(words), spanHit: hit(words, start: 5, end: 70))
        #expect(AriaV2SpanText.wordCap == 60)
        #expect(result == "w5 w6 w7 w8 w9 w10 w11 w12 w13 w14 w15 w16 w17 w18 w19 w20 w21 w22 w23 w24 w25 w26 w27 w28 w29 w30 w31 w32 w33 w34 w35 w36 w37 w38 w39 w40 w41 w42 w43 w44 w45 w46 w47 w48 w49 w50 w51 w52 w53 w54 w55 w56 w57 w58 w59 w60 w61 w62 w63 w64")
    }

    @Test func spanTextShortSpanIsExact() {
        #expect(AriaV2SpanText.rowText(drawer: drawer(words), spanHit: hit(words, start: 2, end: 4)) == "w2 w3")
    }

    @Test func spanTextKeepsWholeGraphemeClusters() {
        let content = "un cafe\u{0301} noir"
        #expect(AriaV2SpanText.rowText(drawer: drawer(content), spanHit: hit(content, start: 1, end: 2)) == "cafe\u{0301}")
    }

    @Test func spanTextWithheldBodyCarriesNone() {
        let span = hit(words, start: 0, end: 3)
        for raw in [Int64(32), 48, 63] {
            #expect(AriaV2SpanText.rowText(drawer: drawer(words, raw: raw), spanHit: span) == nil)
        }
        for raw in [Int64(0), 16] {
            #expect(AriaV2SpanText.rowText(drawer: drawer(words, raw: raw), spanHit: span) == "w0 w1 w2")
        }
    }

    @Test func spanTextStaleVersionFallsBack() {
        #expect(AriaV2SpanText.rowText(
            drawer: drawer(words), spanHit: hit(words, start: 0, end: 3, version: "0000000000000000")) == nil)
    }

    @Test func spanTextWithoutHitIsNone() {
        #expect(AriaV2SpanText.rowText(drawer: drawer(words), spanHit: nil) == nil)
    }

    @Test func spanRowRendersWholeNormalizedSpan() {
        let row = CandidateRowData(
            id: "id-1", subject: "Span subject", bestSpan: "Body first. Body second.",
            eventTime: "2026-01-01T00:00:00Z", score: 0.5,
            spanText: "First sentence here. Second\nline keeps going well past one hundred and twenty grapheme clusters so the old cap would have cut it short, and it does not stop.")
        let expected = "First sentence here. Second line keeps going well past one hundred and twenty grapheme clusters so the old cap would have cut it short, and it does not stop."
        #expect(ResultComposer.renderS1Row(row).components(separatedBy: " · ")[2] == expected)
        #expect(ResultComposer.renderS2Row(row).components(separatedBy: " · ")[2] == expected)
        #expect(ResultComposer.structuredRowObject(row).objectValue?["bestSpan"] == .string(expected))
    }

    @Test func noSpanRowKeepsFirstSentence() {
        let row = CandidateRowData(id: "id-1", subject: "Span subject", bestSpan: "Body first. Body second.",
                                   eventTime: "2026-01-01T00:00:00Z", score: 0.5, spanText: nil)
        let blank = CandidateRowData(id: "id-1", subject: "Span subject", bestSpan: "Body first. Body second.",
                                     eventTime: "2026-01-01T00:00:00Z", score: 0.5, spanText: " \n ")
        let defaulted = CandidateRowData(id: "id-1", subject: "Span subject", bestSpan: "Body first. Body second.",
                                         eventTime: "2026-01-01T00:00:00Z", score: 0.5)
        for candidate in [row, blank, defaulted] {
            #expect(ResultComposer.renderS1Row(candidate).components(separatedBy: " · ")[2] == "Body first.")
            #expect(ResultComposer.renderS2Row(candidate).components(separatedBy: " · ")[2] == "Body first.")
            #expect(ResultComposer.structuredRowObject(candidate).objectValue?["bestSpan"] == .string("Body first."))
        }
    }

    @Test func spanTextEqualToSubjectRendersDash() {
        let row = CandidateRowData(id: "id-1", subject: "Same words", bestSpan: "Body first. Body second.",
                                   eventTime: "2026-01-01T00:00:00Z", score: 0.5, spanText: "Same  words")
        #expect(ResultComposer.renderS1Row(row).components(separatedBy: " · ")[2] == "-")
        #expect(ResultComposer.renderS2Row(row).components(separatedBy: " · ")[2] == "-")
        #expect(ResultComposer.structuredRowObject(row).objectValue?["bestSpan"] == nil)
    }
}

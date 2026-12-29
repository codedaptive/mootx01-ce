import ContextDistillLib
import Foundation
import Testing

@Suite("G-16 public consumer behaviour")
struct G16BehaviourTests {
    @Test(arguments: behaviourWhitespace)
    func compressionEstimatesPythonWhitespaceWordUnits(_ separator: String) async {
        let source = "alpha\(separator)beta\(separator)gamma"
        let block = AttributedEvidenceBlock(sourceID: "words", sourceRevision: "1",
            text: source, attribution: "speaker")
        let result = await LearnedEvidenceCompressor.compress(
            .init(blocks: [block], strategy: .deterministic, targetTokens: 3,
                tokenizerBudgetID: "cl100k_base", workLimit: 10),
            scorer: nil, now: Date(timeIntervalSince1970: 1_700_000_000), deterministic: { $0 })
        #expect(result.actualTokens == 3)
        #expect(result.status == .compressed)
        #expect(result.tokenizerBudgetID == "whitespace-estimate")
        #expect(result.blocks == [block])
    }

    @Test(arguments: behaviourWhitespace)
    func sourceProtectionSpansUsePythonWhitespace(_ separator: String) {
        let source = "zoë:\(separator)not\(separator)ready.\(separator)later"
        // Python splits at scalar offsets 4, 8 and 15. The speaker label ends at
        // 4; the negation clause spans 5..<15, excluding the unrelated last word.
        #expect(LearnedEvidenceCompressor.sourceProtectionSpans(source) == [
            behaviourSpan(source, 0..<4), behaviourSpan(source, 5..<15),
        ])
    }

    @Test(arguments: behaviourWhitespace)
    func learnedCoverageAcceptsPythonWhitespaceGapsAndTail(_ separator: String) async throws {
        // Each case: source, scalar ranges of the scored words, and the expected kept text.
        // The expected text follows the join rule documented in LearnedCompressionJoinVectorTests.
        let cases: [(String, [Range<Int>], String)] = [
            ("alpha\(separator)beta\(separator)gamma\(separator)", [0..<5, 6..<10, 11..<16], "alpha\(separator)beta"),
            ("alpha beta gamma\(separator)", [0..<5, 6..<10, 11..<16], "alpha beta"),
            ("\(separator)alpha beta gamma", [1..<6, 7..<11, 12..<17], "alpha beta"),
        ]
        for (source, ranges, expectedText) in cases {
            let spans = ranges.map { behaviourSpan(source, $0) }
            let block = AttributedEvidenceBlock(sourceID: "coverage", sourceRevision: "1",
                text: source, attribution: "speaker")
            let result = await LearnedEvidenceCompressor.compress(
                .init(blocks: [block], strategy: .learnedRequired, targetTokens: 2,
                    tokenizerBudgetID: "cl100k_base", workLimit: 10, retentionRate: 1),
                scorer: BehaviourTokenScorer(spans: spans), now: Date(timeIntervalSince1970: 1_700_000_000), deterministic: { $0 })
            #expect(result.status == .compressed)
            #expect(result.reason == nil)
            #expect(result.providerIdentity == "g16-behaviour")
            // Scalar-strict: String == uses canonical equivalence, and "\r\n" is a single Character.
            let text = try #require(result.blocks.first).text
            #expect(Array(text.unicodeScalars) == Array(expectedText.unicodeScalars))
            #expect(result.retainedOriginalSpans["coverage"] == Array(spans.prefix(2)))
            #expect(result.actualTokens == 2)
        }
    }

    @Test(arguments: [
        "ordinary detail\n\nİt matters to needle.",
        "ordinary detail\n\nſource evidence for needle.",
        "ordinary detail\n\nprevıous item mentions needle.",
    ])
    func passageViewsKeepIgnoreCaseDependenciesWhole(_ source: String) throws {
        // Python views._groups and views.build_views use re.IGNORECASE for
        // dependent openings and positional phrases. Each input is one intact
        // group, even though the query matches only its second paragraph.
        let pair = try PassageViews.build(body: source, query: "needle", budget: 1)
        for view in [pair.plain, pair.ordered] {
            #expect(view.text == source)
            #expect(view.fullText == source)
            #expect(view.continuation.isEmpty)
            #expect(view.groupOrder == [0])
            #expect(view.spans == [[0, source.unicodeScalars.count]])
            #expect(view.returnedBytes == source.utf8.count)
            #expect(view.complete)
            #expect(!view.budgetHonored)
        }
        #expect(PassageViews.orderReducer(body: source, query: "needle") == source)
        #expect(try PassageViews.skim(body: source, query: "needle", budget: 1) == pair.ordered)
        #expect(try PassageViews.skim(body: source, query: "needle", budget: 1, ordered: false) == pair.plain)
    }
}

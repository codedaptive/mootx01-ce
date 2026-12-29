#if os(macOS) && canImport(CoreAI)
import CorpusKitProviders
import FactExtractionKit
@testable import FactExtractionKitProviders
import Foundation
import Testing

@Suite struct ArcticSpanBudgetTests {
    @Test(arguments: [
        (words: 1_000, budget: 2_046, tokens: 1_002, end: 3_999, graph: 2_048),
        (words: 510, budget: 510, tokens: 512, end: 2_039, graph: 512),
        (words: 1, budget: 2_047, tokens: 0, end: 0, graph: 0),
        (words: 1, budget: 0, tokens: 0, end: 0, graph: 0),
    ])
    func spanBudget2046(row: (words: Int, budget: Int, tokens: Int, end: Int, graph: Int)) throws {
        let vocab = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        defer { try? FileManager.default.removeItem(at: vocab) }
        try "[PAD]\n[UNK]\n[CLS]\n[SEP]\nthe\n".write(to: vocab, atomically: true, encoding: .utf8)
        let tokenizer = try WordPieceTokenizer(contentsOf: vocab, vocabID: "span-budget", maxTokens: Int.max)
        let text = Array(repeating: "the", count: row.words).joined(separator: " ")
        if row.graph == 0 {
            #expect(throws: FactExtractionError.invalidRequest("invalid selector token budget")) {
                try RuntimeArcticFactSelector.splitSource(text: text, maximumContentTokens: row.budget, tokenizer: tokenizer)
            }
            return
        }
        #expect(tokenizer.tokenize(text).count == row.tokens)
        let spans = try? RuntimeArcticFactSelector.splitSource(text: text, maximumContentTokens: row.budget, tokenizer: tokenizer)
        #expect(spans?.count == 1, "budget \(row.budget) must produce one span")
        guard let span = spans?.first else { return }
        #expect(span.text == text)
        #expect(span.startScalar == 0)
        #expect(span.endScalar == row.end)
        #expect(ArcticGraphForm.graphLength(tokens: tokenizer.tokenize(span.text).count, lengths: [512, 2048]) == row.graph)
    }
}
#endif

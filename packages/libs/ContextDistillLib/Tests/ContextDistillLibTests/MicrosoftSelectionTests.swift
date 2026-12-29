// The Microsoft LLMLingua selection contract: percentile projection, protection, native budgets and decoding.

import Foundation
import Testing
@testable import ContextDistillLib

@Suite("Microsoft selection contract")
struct MicrosoftSelectionTests {

    @Test func weightedPercentileUsesStrictThreshold() throws {
        let source = "a b c d"
        let result = output(source, weights: [1,1,6,1], scores: [0.1,0.3,0.7,1], chunks: [0,0,0,0])
        let projected = try LLMLinguaSelection.project(result, source: source, rate: 0.5)
        #expect(projected.text == "d")
        #expect(projected.spans == [result.words[3].span])
    }
    @Test func chunksHaveIndependentThresholdsAndConcatenate() throws {
        let source = "a b c d e f"
        let result = output(source, weights: [1,1,1,1,1,1], scores: [0.1,0.2,0.7,0.8,0.9,1], chunks: [0,0,1,1,2,2])
        #expect(try LLMLinguaSelection.project(result, source: source, rate: 0.5).text == "bdf")
    }
    @Test func forcedTiesSurviveAndUnknownWeightsFail() throws {
        let source = "a b"
        let all = output(source, weights: [1,1], scores: [1,1], chunks: [0,0])
        #expect(try LLMLinguaSelection.project(all, source: source, rate: 0.1).text == source)
        let unknown = output(source, weights: [0,1], scores: [1,1], chunks: [0,0])
        #expect(throws: (any Error).self) { try LLMLinguaSelection.project(unknown, source: source, rate: 0.5) }
    }
    @Test func protectionMatchesExactSurfaceFormsAndPhrases() throws {
        #expect(try LLMLinguaProtection.forceTokens("Not notable; at least 5; CAN’T, maybe; not; Not; x+y + y") == ["\n", "?", "Not", "at least", "CAN’T", "maybe", "not", "+"])
    }
}

extension MicrosoftSelectionTests {
    @Test func nativeCounterControlsEarlyExitAndReceipt() async {
        let block = AttributedEvidenceBlock(sourceID: "source", sourceRevision: "1", text: "a b", attribution: "source")
        let result = await LearnedEvidenceCompressor.compress(.init(blocks: [block], strategy: .learnedPreferred,
            targetTokens: 2, tokenizerBudgetID: "cl100k_base", workLimit: 100), scorer: NativeBudgetScorer(), now: compressionTestNow, deterministic: { $0 })
        #expect(result.status == .compressed)
        #expect(result.blocks[0].text == "b")
        #expect(result.actualTokens == 1)
    }
}

extension MicrosoftSelectionTests {
    @Test func unavailableNativeBudgetIsLabeledEstimate() async {
        let block = AttributedEvidenceBlock(sourceID: "source", sourceRevision: "1", text: "a b", attribution: "source")
        let result = await LearnedEvidenceCompressor.compress(.init(blocks: [block], strategy: .learnedPreferred,
            targetTokens: 1, tokenizerBudgetID: "cl100k_base", workLimit: 100), scorer: nil, now: compressionTestNow, deterministic: { $0 })
        #expect(result.tokenizerBudgetID == "whitespace-estimate")
        #expect(result.actualTokens == 2)
    }
}

extension MicrosoftSelectionTests {
    @Test func capturedMicrosoftFastDecoderProjection() throws {
        struct Word: Decodable { let text: String; let score: Double; let budget: Int; let chunk: Int; let start: Int; let end: Int; let startByte: Int; let endByte: Int }
        struct Fixture: Decodable { let source: String; let rate: Double; let expected: String; let words: [Word] }
        let path = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("Vectors/MicrosoftFastDecoder.json")
        let fixture = try JSONDecoder().decode(Fixture.self, from: Data(contentsOf: path))
        let output = LLMLinguaScoreResult(packageID: "paired-coreai", tokenizerID: "cl100k_base", family: .wordPiece,
            words: fixture.words.map { .init(span: .init(startScalar: $0.start, endScalar: $0.end, startUTF8Byte: $0.startByte, endUTF8Byte: $0.endByte),
                text: $0.text, keepScore: $0.score, chunkIndex: $0.chunk, budgetTokenCount: $0.budget) })
        #expect(try LLMLinguaSelection.project(output, source: fixture.source, rate: fixture.rate).text == fixture.expected)
    }
    @Test func fastDecoderPreservesBoundaryWhitespaceAndCleansPerToken() {
        #expect(LLMLinguaSelection.decode(tokens: ["Hello", ",", "world", "!"], family: .wordPiece) == "Hello, world!")
        #expect(LLMLinguaSelection.decode(tokens: ["##first", "##tail", "do not", "n't", "\n"], family: .wordPiece) == "##firsttail don'tn't \n")
        #expect(LLMLinguaSelection.decode(tokens: ["▁first▁word", "▁next", "\n"], family: .sentencePiece) == "firstword next\n")
        #expect(LLMLinguaSelection.decode(tokens: ["\n", "▁next", "▁"], family: .sentencePiece) == "\n next ")
    }
}

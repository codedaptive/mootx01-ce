@testable import FactExtractionKitProviders
import Testing

@Suite struct CrossEncoderJudgeTextFormatTests {
    /// Expected values from the lab's `checker_text.split_sentences` (the
    /// chunkmax-v2 regex) run in Python on each text.
    @Test(arguments: [
        ("a。 。b", ["a。", "。", "b"]),
        ("Hi. there!  ok？\n\n終。", ["Hi.", "there!", "ok？", "\n", "\n", "終。"]),
        ("  。  ", ["。"]),
        ("e.g.\u{3000}x", ["e.g.", "x"])
    ]) func chunkmaxV2MatchesTheLabSplitter(text: String, expected: [String]) {
        #expect(CrossEncoderJudgeText.splitSentences(text, format: .chunkmaxV2) == expected)
    }
}

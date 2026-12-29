@testable import FactExtractionKitProviders
import Testing

@Suite struct CrossEncoderPromptFormatTests {
    @Test func rawValues() {
        #expect(CrossEncoderPromptFormat.chunkmaxV1.rawValue == "cross-encoder-nli-chunkmax-v1")
        #expect(CrossEncoderPromptFormat.chunkmaxV2.rawValue == "cross-encoder-nli-chunkmax-v2")
    }

    @Test func allCases() {
        #expect(CrossEncoderPromptFormat.allCases == [.chunkmaxV1, .chunkmaxV2])
    }

    @Test func knownRawValue() {
        #expect(CrossEncoderPromptFormat(rawValue: "cross-encoder-nli-chunkmax-v1") == .chunkmaxV1)
    }

    @Test func unknownRawValue() {
        #expect(CrossEncoderPromptFormat(rawValue: "cross-encoder-nli-chunkmax-v3") == nil)
    }
}

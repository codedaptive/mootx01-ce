import Foundation
import Testing
import CorpusKit
import CorpusKitProviders
import EngramLib

private struct MiniLMVectors: Decodable {
    struct Tokens: Decodable { let provider: String, input: String; let tokens: [Int32] }
    struct Embedding: Decodable {
        let provider: String, input: String
        let block0: UInt64, block1: UInt64, block2: UInt64, block3: UInt64
        let floatBits: [UInt32]
    }
    let tokenizerVectors: [Tokens], engramVectors: [Embedding]
}

@Suite("MiniLM conformance")
struct MiniLMConformanceTests {
    /// SPEC C-8b; twin: minilm_conformance_tests.rs minilm_tokenizer_matches_canonical and minilm_matches_canonical_engrams.
    @Test func miniLMMatchesSharedFixture() async throws {
        let fixture = try JSONDecoder().decode(MiniLMVectors.self,
            from: Data(contentsOf: sharedVectorsURL(for: "embedding_provider_vectors.json")))
        let tokenRows = fixture.tokenizerVectors.filter { $0.provider == "minilm" }
        let embeddingRows = fixture.engramVectors.filter { $0.provider == "minilm" }
        #expect(!tokenRows.isEmpty && !embeddingRows.isEmpty)
        let tokenizer = DeterministicTokenizer(vocabID: "minilm-l6-v2")
        let provider = MiniLMTextProvider(inference: { tokens in
            (0..<384).map { dimension in
                var acc = UInt64(0x9E37_79B9_7F4A_7C15) &* UInt64(dimension + 1)
                for token in tokens { acc = acc &* 1_099_511_628_211 &+ UInt64(UInt32(bitPattern: token)) }
                return Float(Int64(acc % 65_536) - 32_768) / 32_768
            }
        })
        for row in tokenRows { #expect(tokenizer.tokenize(row.input) == row.tokens, "tokens for \(row.input)") }
        for row in embeddingRows {
            let engram = try await provider.embed(row.input)
            #expect([engram.block0, engram.block1, engram.block2, engram.block3] ==
                    [row.block0, row.block1, row.block2, row.block3], "engram for \(row.input)")
            #expect(try await provider.embedFloat(row.input).map(\.bitPattern) == row.floatBits, "floats for \(row.input)")
        }
    }

    /// INTERFACE:1514-1516; twin: minilm_conformance_tests.rs minilm_empty_input_is_zero_engram.
    @Test func minilmEmptyInputIsZeroEngram() async throws {
        let provider = MiniLMTextProvider(inference: { _ in throw EmptyInferenceCalled() })
        #expect(try await provider.embed("") == .zero)
        #expect(try await provider.embedFloat("").isEmpty)
    }
}

private struct EmptyInferenceCalled: Error {}

import CryptoKit
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import Testing

extension CrossEncoderJudgeIntegrationTests {
    @Test func claimRendererMatchesVectors() throws {
        let vectors = try Self.vectors()
        #expect(vectors.cases.count == 20)
        #expect(vectors.extraCases.count == 4)
        for row in vectors.rows {
            #expect(CrossEncoderJudgeText.claim(try JudgeClaim.candidate(row.claim)) == row.claim, "\(row.rowID)")
        }
    }

    @Test func tokenizerMatchesEdges() throws {
        let tokenizer = try Self.tokenizer()
        let edges = try Self.edges()
        #expect(edges.encodings.count == 14)
        for edge in edges.encodings {
            #expect(tokenizer.encode(edge.text) == edge.ids, "\(edge.text)")
        }
    }

    @Test func splitAndPackMatchEdges() throws {
        let tokenizer = try Self.tokenizer()
        for edge in try Self.edges().packing {
            let sentences = CrossEncoderJudgeText.splitSentences(edge.text)
            #expect(sentences == edge.sentences, "\(edge.text)")
            #expect(CrossEncoderJudgeText.packChunks(sentences, size: 400, count: { tokenizer.encode($0).count }) == edge.chunks)
        }
        #expect(CrossEncoderJudgeText.chunkTokens == 400)
    }

    @Test func pairIDsMatchEdges() throws {
        let tokenizer = try Self.tokenizer()
        for pair in try Self.edges().pairs {
            #expect(tokenizer.pairIDs(pair.chunk, pair.claim, maxTokens: 512) == pair.ids)
        }
    }

    @Test func chunksAndPairIDsMatchVectors() throws {
        let tokenizer = try Self.tokenizer()
        for row in try Self.vectors().rows where !row.overLimit {
            let sentences = CrossEncoderJudgeText.splitSentences(row.text)
            let chunks = CrossEncoderJudgeText.packChunks(sentences, size: 400, count: { tokenizer.encode($0).count })
            #expect(chunks == row.chunks.map(\.text), "\(row.rowID)")
            for (text, expected) in zip(chunks, row.chunks) {
                #expect(tokenizer.pairIDs(text, row.claim, maxTokens: 512) == expected.inputIDs, "\(row.rowID)")
            }
        }
    }
}

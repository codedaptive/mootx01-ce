import CryptoKit
import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import Testing

extension CrossEncoderJudgeIntegrationTests {
    @Test(arguments: [512, 873]) func overLimitRefusedBeforeScoring(maxTokens: Int) async throws {
        let row = try #require(Self.vectors().extraCases.first { $0.rowID == "extra:claim-over-limit" })
        let tokenizer = try Self.tokenizer()
        let scorer = Scorer([0.5])
        let judge = CrossEncoderJudge(tokenizer: tokenizer, scorer: scorer, maxTokens: maxTokens)
        let reason = "cross-encoder judge: claim is 873 tokens with the pair's specials, leaving no premise token in the package's max_tokens \(maxTokens)"
        await #expect(throws: FactExtractionError.inferenceFailed(reason)) {
            _ = try await judge.judge(JudgeClaim.candidate(row.claim), spanText: row.text, source: .localOnly)
        }
        #expect(await scorer.recorded().isEmpty)
    }

    @Test func maxOverChunksAndPaddedFeed() async throws {
        let row = try #require(Self.vectors().extraCases.first { $0.rowID == "extra:multi-chunk" })
        #expect(row.chunks.count == 3)
        let scorer = Scorer([0.2, 0.9, 0.4])
        let judge = CrossEncoderJudge(tokenizer: try Self.tokenizer(), scorer: scorer, maxTokens: 512)
        let result = try await judge.judge(JudgeClaim.candidate(row.claim), spanText: row.text, source: .localOnly)
        #expect(result.localConfidence == 0.9)
        let calls = await scorer.recorded()
        #expect(calls.count == 3)
        for (call, chunk) in zip(calls, row.chunks) {
            let padding: Int = 512 - chunk.inputIDs.count
            let expectedIDs: [Int32] = chunk.inputIDs + [Int32](repeating: 0, count: padding)
            let expectedMask: [Float] = [Float](repeating: 1, count: chunk.inputIDs.count) + [Float](repeating: 0, count: padding)
            #expect(call.0 == expectedIDs)
            #expect(call.1 == expectedMask)
        }
    }

    @Test(arguments: [Double.nan, -0.1, 1.1]) func invalidProbabilityRefused(value: Double) async throws {
        let scorer = Scorer([value])
        let judge = CrossEncoderJudge(tokenizer: try Self.tokenizer(), scorer: scorer, maxTokens: 512)
        let candidate = FactJudgeCandidate(template: "event", variant: nil, fields: [:])
        await #expect(throws: FactExtractionError.inferenceFailed("cross-encoder judge: P(true) is not a probability")) {
            _ = try await judge.judge(candidate, spanText: "A sentence.", source: .localOnly)
        }
        #expect(await scorer.recorded().count == 1)
    }
}

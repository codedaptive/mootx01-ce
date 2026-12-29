import FactExtractionKit
@testable import FactExtractionKitProviders
import FactExtractionKitTestSupport
import Foundation
import Testing

@Suite struct CrossEncoderJudgeFormatAndRungsTests {
    @Test func v2JudgePadsEachChunkAndTakesMaximum() async throws {
        let root = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: root, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: root) }
        let url = root.appendingPathComponent("tokenizer.json")
        try Data(CrossEncoderJudgeV2Package.tokenizer.utf8).write(to: url)
        let tokenizer = try CrossEncoderTokenizer(url: url)
        let scorer = CrossEncoderJudgeTestSupport.Scorer()
        let judge = CrossEncoderJudge(tokenizer: tokenizer, scorer: scorer, maxTokens: 512, format: .chunkmaxV2, rungs: [64, 128, 256, 512])
        let candidate = FactJudgeCandidate(template: "event", variant: nil, fields: [:])
        let span = String(repeating: "a。", count: 450)
        #expect(try await judge.score(candidate, spanText: span) == 0.9)
        let calls = await scorer.recorded()
        #expect(calls.count >= 2)
        for (ids, mask) in calls {
            let real = mask.filter { $0 == 1 }.count
            let rung = try #require([64, 128, 256, 512].first { $0 >= real })
            #expect(ids.count == rung)
            #expect(mask == Array(repeating: Float(1), count: real) + Array(repeating: Float(0), count: rung - real))
            #expect(ids.suffix(rung - real).allSatisfy { $0 == 0 })
        }
    }

}

import FactExtractionKitProviders
import Foundation

enum CrossEncoderJudgeTestSupport {
    actor Scorer: CrossEncoderPairScorer {
        var calls: [([Int32], [Float])] = []
        func pTrue(inputIDs: [Int32], attentionMask: [Float]) async throws -> Double {
            calls.append((inputIDs, attentionMask))
            return calls.count == 2 ? 0.9 : 0.2
        }
        func recorded() -> [([Int32], [Float])] { calls }
    }

}

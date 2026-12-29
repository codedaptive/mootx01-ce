import FactExtractionKit
@testable import FactExtractionKitProviders
import Foundation

extension CrossEncoderJudgeIntegrationTests {
    actor Scorer: CrossEncoderPairScorer {
        let values: [Double]
        var calls: [([Int32], [Float])] = []
        init(_ values: [Double]) { self.values = values }
        func pTrue(inputIDs: [Int32], attentionMask: [Float]) async throws -> Double {
            calls.append((inputIDs, attentionMask))
            return values[min(calls.count - 1, values.count - 1)]
        }
        func recorded() -> [([Int32], [Float])] { calls }
    }
}

/// A copy of the unit target's (`Tests/FactExtractionKitTests/LocalScoringJudge.swift`).
extension FactJudgment {
    /// The confidence of a local verdict; nil for any other.
    var localConfidence: Double? {
        if case .local(let confidence) = self { return confidence }
        return nil
    }
}

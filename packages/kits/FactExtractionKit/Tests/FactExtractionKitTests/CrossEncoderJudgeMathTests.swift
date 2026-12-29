import FactExtractionKit
@testable import FactExtractionKitProviders
import Foundation
import Testing

@Suite struct CrossEncoderJudgeMathTests {
    @Test(arguments: [(1, 64), (64, 64), (65, 128), (512, 512)])
    func smallestRung(length: Int, expected: Int) {
        #expect(CrossEncoderJudgeMath.rung(for: length, rungs: [64, 128, 256, 512]) == expected)
    }

    @Test func softmaxUsesOnlyLabelsAndSupportIndex() throws {
        #expect(abs(try CrossEncoderJudgeMath.probability(scores: [0, 0, 0], labels: 3, supportIndex: 0) - 0.3333333333333333) < 1e-12)
        #expect(abs(try CrossEncoderJudgeMath.probability(scores: [log(3), 0, 0], labels: 3, supportIndex: 0) - 0.6) < 1e-12)
        let scores = [0.0, log(3), 0] + Array(repeating: 1000.0, count: 29)
        #expect(abs(try CrossEncoderJudgeMath.probability(scores: scores, labels: 3, supportIndex: 1) - 0.6) < 1e-12)
    }

    @Test func rungPastLastReturnsLength() {
        #expect(CrossEncoderJudgeMath.rung(for: 600, rungs: [64, 512]) == 600)
    }

    @Test func emptyRungsReturnLength() {
        #expect(CrossEncoderJudgeMath.rung(for: 600, rungs: []) == 600)
    }

    @Test func probabilityRejectsSupportIndexAtLabels() {
        #expect(throws: FactExtractionError.inferenceFailed("cross-encoder judge: P(true) is not a probability")) {
            try CrossEncoderJudgeMath.probability(scores: [0, 0], labels: 2, supportIndex: 2)
        }
    }

    @Test func probabilityRejectsMoreLabelsThanScores() {
        #expect(throws: FactExtractionError.inferenceFailed("cross-encoder judge: P(true) is not a probability")) {
            try CrossEncoderJudgeMath.probability(scores: [0, 0], labels: 3, supportIndex: 1)
        }
    }

    @Test func probabilityRejectsZeroLabels() {
        #expect(throws: FactExtractionError.inferenceFailed("cross-encoder judge: P(true) is not a probability")) {
            try CrossEncoderJudgeMath.probability(scores: [0], labels: 0, supportIndex: 0)
        }
    }

    @Test func probabilityRejectsNaNAmongLabels() {
        #expect(throws: FactExtractionError.inferenceFailed("cross-encoder judge: P(true) is not a probability")) {
            try CrossEncoderJudgeMath.probability(scores: [0, .nan, 0], labels: 3, supportIndex: 0)
        }
    }
}

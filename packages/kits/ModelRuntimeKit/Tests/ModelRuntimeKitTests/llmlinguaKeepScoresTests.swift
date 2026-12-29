#if (os(macOS) || os(iOS)) && canImport(CoreAI)
import Foundation
import Testing
import ModelRuntimeKit
@testable import ModelRuntimeKitProviders

extension LLMLinguaCoreAIBackendTests {
    @Test func logitsBecomeTheSoftmaxKeepColumn() throws {
        var logits = [Float](repeating: 0, count: 1_024)
        logits[0] = 0; logits[1] = 0          // equal logits: 0.5
        logits[2] = 2; logits[3] = -1         // drop wins by 3
        let scores = try llmlinguaKeepScores(logits: logits, count: 2)
        #expect(scores.count == 2)
        #expect(abs(scores[0] - 0.5) < 1e-12)
        #expect(abs(scores[1] - 1 / (1 + exp(3.0))) < 1e-12)
        logits[0] = 10_000; logits[1] = 10_001
        #expect(abs(try llmlinguaKeepScores(logits: logits, count: 1)[0] - 0.7310585786) < 1e-9)
        logits[1] = .nan
        #expect(throws: RuntimeFailure.self) { try llmlinguaKeepScores(logits: logits, count: 1) }
        #expect(throws: RuntimeFailure.self) { try llmlinguaKeepScores(logits: [0, 0], count: 1) }
    }

    @Test func fp16KeepLogitMatchesTheSingleGraphLogistic() throws {
        var differences = [Float16](repeating: 0, count: 512)
        differences[0] = 0; differences[1] = -3; differences[2] = 7.25
        let scores = try llmlinguaKeepScores(keepLogits: differences, count: 3)
        // Same probabilities the single-graph path gives for logits [drop, keep] = [0, d].
        var logits = [Float](repeating: 0, count: 1_024)
        logits[3] = -3; logits[5] = 7.25
        let reference = try llmlinguaKeepScores(logits: logits, count: 3)
        #expect(scores.count == 3)
        for (score, expected) in zip(scores, reference) { #expect(abs(score - expected) < 1e-12) }
        // Near-certain keeps stay distinct, which an fp16 probability (step ~0.0005 near 1) would not.
        differences[3] = 7.0; differences[4] = 7.5
        let near = try llmlinguaKeepScores(keepLogits: differences, count: 5)
        #expect(near[3] < near[4])
        differences[1] = .nan
        #expect(throws: RuntimeFailure.self) { try llmlinguaKeepScores(keepLogits: differences, count: 3) }
        differences[1] = .infinity
        #expect(throws: RuntimeFailure.self) { try llmlinguaKeepScores(keepLogits: differences, count: 3) }
        #expect(throws: RuntimeFailure.self) { try llmlinguaKeepScores(keepLogits: [0.5], count: 1) }
    }
}
#endif

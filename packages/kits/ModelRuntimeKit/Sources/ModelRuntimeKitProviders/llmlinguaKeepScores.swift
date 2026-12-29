#if (os(macOS) || os(iOS)) && canImport(CoreAI)
import CoreAI
import Foundation
import ModelRuntimeKit

/// Keep probabilities from the single-graph export's interleaved
/// [drop, keep] logits: softmax column 1, written as a logistic of the
/// difference so it never exponentiates a large logit.
func llmlinguaKeepScores(logits: [Float], count: Int) throws -> [Double] {
    guard logits.count == LLMLinguaWindow.length * 2, count <= LLMLinguaWindow.length else {
        throw RuntimeFailure.inferenceFailed
    }
    return try (0..<count).map { position in
        let drop = Double(logits[position * 2])
        let keep = Double(logits[position * 2 + 1])
        guard drop.isFinite, keep.isFinite else { throw RuntimeFailure.inferenceFailed }
        return 1 / (1 + exp(drop - keep))
    }
}

/// Keep probabilities from the Neural Engine export's fp16 `keep_logit`
/// output (keep logit minus drop logit): the same logistic as the
/// single-graph path, computed in Double.
func llmlinguaKeepScores(keepLogits: [Float16], count: Int) throws -> [Double] {
    guard keepLogits.count == LLMLinguaWindow.length, count <= LLMLinguaWindow.length else {
        throw RuntimeFailure.inferenceFailed
    }
    return try keepLogits.prefix(count).map { value in
        let difference = Double(value)
        guard difference.isFinite else { throw RuntimeFailure.inferenceFailed }
        return 1 / (1 + exp(-difference))
    }
}
#endif

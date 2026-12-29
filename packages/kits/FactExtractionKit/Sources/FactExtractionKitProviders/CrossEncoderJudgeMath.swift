import FactExtractionKit
import Foundation

/// The cross-encoder judge's arithmetic around the model: which input length
/// a pair is fed at, and P(true) from a `cross-encoder-judge-v2` asset's
/// scores. Pure functions.
public enum CrossEncoderJudgeMath {
    /// The smallest of `rungs` (ascending) that holds `length` tokens: the
    /// length the pair is right-padded to. A package's rungs end at its
    /// `max_tokens`, which a pair never exceeds; past the last rung, `length`
    /// itself.
    public static func rung(for length: Int, rungs: [Int]) -> Int {
        rungs.first { $0 >= length } ?? length
    }

    /// The softmax of `scores[0..<labels]` at `supportIndex`, computed in
    /// Double after shifting by the largest of those scores; the columns past
    /// `labels` are not read.
    ///
    /// - Throws: `FactExtractionError.inferenceFailed("cross-encoder judge:
    ///   P(true) is not a probability")` when `supportIndex` is not below
    ///   `labels` or `scores` has fewer than `labels` columns, or the result is
    ///   not finite or lies outside [0, 1] (a non-finite score).
    public static func probability(scores: [Double], labels: Int, supportIndex: Int) throws -> Double {
        let refusal = FactExtractionError.inferenceFailed("cross-encoder judge: P(true) is not a probability")
        guard labels > 0, labels <= scores.count, (0..<labels).contains(supportIndex),
              let top = scores[..<labels].max() else { throw refusal }
        let exponentials = scores[..<labels].map { exp($0 - top) }
        let p = exponentials[supportIndex] / exponentials.reduce(0, +)
        guard p.isFinite, (0...1).contains(p) else { throw refusal }
        return p
    }
}

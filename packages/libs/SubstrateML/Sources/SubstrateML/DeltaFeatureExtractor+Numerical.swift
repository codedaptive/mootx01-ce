// DeltaFeatureExtractor+Numerical.swift
//
// Numerical trajectory analysis of `DeltaFeatureExtractor` (DeltaFeatureExtractor.swift).

import Foundation

extension DeltaFeatureExtractor {
    // MARK: - Numerical analysis

    /// Classify the trajectory of a numerical observation sequence.
    ///
    /// Detection order (early-exit):
    ///   1. M = 1 → STATIC.
    ///   2. All diffs zero → STATIC.
    ///   3. All diffs positive or all negative → MONOTONE.
    ///   4. M ≥ 3 and diffs strictly alternate sign across all steps → OSCILLATING.
    ///   5. Otherwise → DIVERGENT.
    ///
    /// - Parameters:
    ///   - sequence: Chronologically ordered (value, timestamp) pairs. Oldest first.
    ///   - decayLambda: Confidence for a MONOTONE result. Default 0.8 reflects the
    ///     high decay rate of NUM features (SUBSTRATEML_SPEC § 5.24.1).
    public static func analyzeNumerical(
        sequence: [(value: Double, timestamp: Date)],
        decayLambda: Float32 = 0.8
    ) -> DeltaAnalysis {
        let M = sequence.count

        guard M > 1 else {
            let v = sequence.isEmpty ? 0.0 : sequence[0].value
            return DeltaAnalysis(deltaType: .static, terminalValue: String(v),
                                 convergenceScore: 1.0, slope: nil, confidence: 1.0)
        }

        let terminal = sequence[M - 1].value
        let terminalStr = String(terminal)

        // Consecutive differences: diffs[i] = seq[i+1].value - seq[i].value
        let values = sequence.map { $0.value }
        let diffs = zip(values.dropFirst(), values).map { $0 - $1 }

        let posCount = diffs.filter { $0 > 0 }.count
        let negCount = diffs.filter { $0 < 0 }.count

        // STATIC: no variation across any step. Slope is nil rather than 0.0:
        // there is no trend, and 0.0 would read as a measured flat trend.
        if posCount == 0 && negCount == 0 {
            return DeltaAnalysis(deltaType: .static, terminalValue: terminalStr,
                                 convergenceScore: 1.0, slope: nil, confidence: 1.0)
        }

        // MONOTONE: every difference shares the same non-zero sign. The only
        // classification that carries a slope: every step moves the same way,
        // so the mean per-step diff is the net trend.
        if posCount == diffs.count || negCount == diffs.count {
            let slope = Float32(diffs.reduce(0, +) / Double(diffs.count))
            return DeltaAnalysis(deltaType: .monotone, terminalValue: terminalStr,
                                 convergenceScore: 1.0, slope: slope, confidence: decayLambda)
        }

        // OSCILLATING: sign strictly alternates across all consecutive steps.
        if diffs.count >= 2 {
            let signs = diffs.map { $0 > 0 ? 1 : ($0 < 0 ? -1 : 0) }
            let allAlternate = zip(signs, signs.dropFirst()).allSatisfy { $0 * $1 < 0 }
            if allAlternate {
                return DeltaAnalysis(deltaType: .oscillating, terminalValue: terminalStr,
                                     convergenceScore: 0.0, slope: nil, confidence: 0.0)
            }
        }

        // DIVERGENT: mixed signs without strict alternation. A mean of mixed-sign
        // diffs is not a trend, so no slope is reported.
        return DeltaAnalysis(deltaType: .divergent, terminalValue: terminalStr,
                             convergenceScore: 0.0, slope: nil, confidence: 0.0)
    }
}

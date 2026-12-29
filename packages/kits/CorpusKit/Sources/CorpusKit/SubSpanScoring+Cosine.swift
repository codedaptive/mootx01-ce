// SubSpanScoring+Cosine.swift
//
// `SubSpanScoring.cosineSimilarity`: the inline cosine over raw float vectors.

import Foundation

extension SubSpanScoring {

    // MARK: - Cosine similarity (inline, no SynapseKit dependency)

    /// L2-normalised cosine similarity between two equal-length float32 vectors.
    ///
    /// Returns a value in [−1, 1]: 1.0 = identical direction, −1.0 = opposite,
    /// 0.0 = orthogonal. Returns 0.0 when either vector is all-zero (no signal).
    ///
    /// **Why inline:** sub-span scoring is the only call site for on-the-fly
    /// cosine over raw `[Float]` arrays. Adding a SynapseKit import only for this
    /// one computation would introduce a dependency edge that doesn't exist
    /// anywhere else in CorpusKit core. The pure arithmetic is tiny and correct.
    ///
    /// **Cross-port:** IEEE-754 float32 `+` and `*` are the same in Swift and
    /// Rust on the same hardware. The result is reproducible-within-config, NOT
    /// four-way bit-identical (the DenseMetric determinism note applies here too).
    ///
    /// Exposed `internal` for testing. Not part of the public SDK surface.
    static func cosineSimilarity(_ a: [Float], _ b: [Float]) -> Float {
        guard a.count == b.count, !a.isEmpty else { return 0.0 }
        var dot: Float = 0
        var normA: Float = 0
        var normB: Float = 0
        for i in 0..<a.count {
            dot   += a[i] * b[i]
            normA += a[i] * a[i]
            normB += b[i] * b[i]
        }
        let denom = normA.squareRoot() * normB.squareRoot()
        guard denom > 0 else { return 0.0 }
        return dot / denom
    }
}

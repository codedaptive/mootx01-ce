// DreamingDecision+Scoring.swift
//
// The pair key and contrastive score `DreamingDecision.decide` (DreamingDecision.swift) uses.

import Foundation

extension DreamingDecision {
    /// Canonical, order-independent key for an endpoint pair, so A↔B and
    /// B↔A collapse to one candidate. The daemon's co-recall helpers call this function.
    public static func candidateKey(_ a: String, _ b: String) -> String {
        a <= b ? "\(a)|\(b)" : "\(b)|\(a)"
    }

    /// InfoNCE-inspired contrastive confidence in `[0, 1]` (step 3).
    /// Positive logit = mean derived reward of the evidence targets;
    /// negative logit = `baseline` (the policy's `minSuccessRate`); two-way
    /// softmax at `temperature`. No evidence → 0. Exponentials are computed
    /// in `Double` and narrowed to `Float`.
    public static func contrastiveConfidence(
        evidenceTargets: [String],
        rewardByTarget: [String: Float],
        baseline: Float
    ) -> Float {
        guard !evidenceTargets.isEmpty else { return 0 }
        var sum: Float = 0
        for target in evidenceTargets { sum += rewardByTarget[target] ?? 0 }
        let mean = sum / Float(evidenceTargets.count)
        let pos = exp(Double(mean) / temperature)
        let neg = exp(Double(baseline) / temperature)
        return Float(pos / (pos + neg))
    }
}

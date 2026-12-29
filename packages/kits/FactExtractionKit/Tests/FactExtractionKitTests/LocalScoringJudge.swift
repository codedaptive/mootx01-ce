// LocalScoringJudge.swift
//
// Test helper: a test judge that scores on the device implements `score`, and
// its verdict is that confidence (`FactJudgment.local`), whatever the source's
// access posture, as every on-device judge in the product does.

import FactExtractionKit

/// A test judge whose verdict is its `score`.
protocol LocalScoringJudge: FactJudge {
    func score(_ candidate: FactJudgeCandidate, spanText: String) async throws -> Double
}

extension LocalScoringJudge {
    func judge(_ candidate: FactJudgeCandidate, spanText: String, source: FactSourceAccess) async throws -> FactJudgment {
        .local(confidence: try await score(candidate, spanText: spanText))
    }
}

extension FactJudgment {
    /// The confidence of a local verdict; nil for any other.
    var localConfidence: Double? {
        if case .local(let confidence) = self { return confidence }
        return nil
    }
}

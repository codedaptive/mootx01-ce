// RecallFormula+defaultParameters.swift — GeniusLocusKit

import Foundation

extension RecallFormula {
    /// Every formula's default parameter table. A formula without tunable
    /// constants has an empty table.
    public var defaultParameters: [String: Float] {
        switch self {
        case .logBlend:
            return ["bm25Penalty": 0.55]
        case .rankConsensus:
            return ["k": 60, "bonusTop5": 0.05, "bonusTop10": 0.02, "bonusTop20": 0.01]
        case .rrf:
            return ["k": 60]
        case .logAgreement, .evidence:
            return Self.rankUtilityLaneWeights
        case .softOr, .softAnd:
            return Self.rankUtilityLaneWeights.merging(["p": 2]) { $1 }
        case .weighted, .raw, .discriminative, .lexical, .crossRerank:
            return [:]
        }
    }

    /// The rank-utility formulas' default lane weights and `missing` rule
    /// (see `logAgreement`). The keys are `w_<lane>` over
    /// `RecallCandidateBuffer.laneRankKeys`.
    static let rankUtilityLaneWeights: [String: Float] = [
        "w_locus": 0, "w_graph": 0, "w_bm25": 1, "w_hamming": 0, "w_dense": 1, "w_span": 1, "w_cross": 1,
        "missing": 0,
    ]
}

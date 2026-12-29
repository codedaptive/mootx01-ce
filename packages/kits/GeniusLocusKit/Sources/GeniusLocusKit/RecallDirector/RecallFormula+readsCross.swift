// RecallFormula+readsCross.swift — GeniusLocusKit

import Foundation

extension RecallFormula {
    /// Whether the formula, under its resolved `parameters`, reads the
    /// `cross` column, so the unionBest lane scores it (a pair inference per
    /// head row). The rank-utility formulas read the cross ORDER when the
    /// `w_cross` weight is positive.
    func readsCross(parameters: [String: Float]) -> Bool {
        switch self {
        case .crossRerank, .rankConsensus:
            return true
        case .logAgreement, .softOr, .softAnd, .evidence:
            return (parameters["w_cross"] ?? 0) > 0
        case .weighted, .raw, .discriminative, .rrf, .lexical, .logBlend:
            return false
        }
    }
}

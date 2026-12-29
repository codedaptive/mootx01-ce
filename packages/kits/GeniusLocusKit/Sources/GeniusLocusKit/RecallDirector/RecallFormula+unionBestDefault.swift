// RecallFormula+unionBestDefault.swift — GeniusLocusKit

import Foundation

extension RecallFormula {
    /// The formula a scoring strategy means when neither the Shape nor the
    /// manifest names one, for the unionBest lane. `.rrf` has no distinct
    /// fusion on unionBest (its lanes are scored, not ranked) and means `raw`.
    static func unionBestDefault(for scoring: GLKRecallScoring) -> RecallFormula {
        switch scoring {
        case .matrixAware: return .weighted
        case .raw, .rrf: return .raw
        case .discriminative: return .discriminative
        }
    }
}

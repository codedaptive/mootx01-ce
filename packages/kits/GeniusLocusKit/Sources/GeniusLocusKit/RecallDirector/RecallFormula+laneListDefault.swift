// RecallFormula+laneListDefault.swift — GeniusLocusKit

import Foundation

extension RecallFormula {
    /// The formula a scoring strategy means on the hybrid and corpus-only
    /// lanes when neither the Shape nor the manifest names one: `.raw` is the
    /// ordered list merge (`raw`: each row's `final` is the score of the first
    /// list that holds it and the selector is the lane-priority order); every
    /// other strategy is the reciprocal-rank fusion (`rrf`), `.matrixAware`
    /// and `.discriminative` recording their degraded stage on the way.
    static func laneListDefault(for scoring: GLKRecallScoring) -> RecallFormula {
        scoring == .raw ? .raw : .rrf
    }
}

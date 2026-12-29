// RecallRanker+normalised.swift — GeniusLocusKit

import Foundation

extension RecallRanker {
    /// Min-max normalise a raw column (NaN = not scored) to [0, 1] over the
    /// populated slots, treating unscored slots as 0 before scaling: the same
    /// rule `RecallCandidateBuffer.normalizeFinals` applies to the lane
    /// columns, so a formula that mixes `span` with the normalised columns
    /// mixes like with like.
    static func normalised(_ column: [Float], count: Int) -> [Float] {
        guard count > 0 else { return [] }
        var copy = [Float](repeating: 0, count: count)
        for i in 0..<count where !column[i].isNaN { copy[i] = column[i] }
        var lo = copy[0], hi = copy[0]
        for i in 1..<count {
            if copy[i] < lo { lo = copy[i] }
            if copy[i] > hi { hi = copy[i] }
        }
        let range = hi - lo
        if range == 0 {
            if lo != 0 { for i in 0..<count { copy[i] = 0.5 } }
        } else {
            for i in 0..<count { copy[i] = (copy[i] - lo) / range }
        }
        return copy
    }
}

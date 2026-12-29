// RecallRanker+rankUtilityTerms.swift — GeniusLocusKit

import Foundation

extension RecallRanker {
    /// One lane's vote in the rank-utility formulas: its weight and the
    /// row's rank utility under it.
    struct RankUtilityTerm: Equatable {
        let weight: Double
        let utility: Double
    }

    /// Per row, in `laneRankKeys` order, one term per participating lane
    /// (`w_<lane>` > 0): the rank utility `(N − rank + 0.5) / N` when the lane
    /// ranked the row; at `missing` ≥ 1 the worst utility `0.5 / N` when it
    /// did not, else no term. A row left with no term carries one term at
    /// the worst utility, so it scores the floor every ranked row clears and
    /// the formulas stay finite.
    static func rankUtilityTerms(rows: RecallCandidateBuffer, parameters: [String: Float]) -> [[RankUtilityTerm]] {
        let n = rows.count
        let worst = 0.5 / Double(n)
        let missingIsWorst = (parameters["missing"] ?? 0) >= 1
        var terms = [[RankUtilityTerm]](repeating: [], count: n)
        for lane in RecallCandidateBuffer.laneRankKeys {
            let w = Double(parameters["w_\(lane)"] ?? 0)
            guard w > 0 else { continue }
            let ranks = rows.laneRank[lane]
            for i in 0..<n {
                let rank = ranks?[i] ?? 0
                if rank > 0 {
                    // A lane rank is the row's position in that lane's own
                    // list, which can be deeper than the pool (the lexical
                    // list runs to depth 1000); a rank past the pool size is
                    // the worst utility, never a negative one (a negative
                    // utility would make logAgreement NaN).
                    let bounded = min(rank, n)
                    terms[i].append(RankUtilityTerm(weight: w, utility: (Double(n) - Double(bounded) + 0.5) / Double(n)))
                } else if missingIsWorst {
                    terms[i].append(RankUtilityTerm(weight: w, utility: worst))
                }
            }
        }
        for i in 0..<n where terms[i].isEmpty {
            terms[i] = [RankUtilityTerm(weight: 1, utility: worst)]
        }
        return terms
    }
}

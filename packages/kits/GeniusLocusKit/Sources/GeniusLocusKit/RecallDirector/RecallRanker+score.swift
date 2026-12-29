// Over 150 lines: score(rows:context:) is one function; splitting its body would be a logic change.
// RecallRanker+score.swift — GeniusLocusKit

import Foundation

extension RecallRanker {
    /// The formula switch: one score per populated slot.
    static func score(rows: RecallCandidateBuffer, context: RecallRankContext) -> [Float] {
        let n = rows.count
        var scores = [Float](repeating: 0, count: n)
        guard n > 0 else { return scores }
        switch context.formula {
        case .weighted:
            let budget = context.budget ?? RecallSignalBudget.resolve(
                weights: .uniform, signalWeight: context.laneWeight, absentColumns: [])
            let w = context.laneWeight
            let shapeLocus        = w("locus")
            let shapeBM25         = w("bm25")
            let shapeHamming      = w("hamming")
            let shapeDense        = w("dense")
            let shapeSpan         = w("span")
            let shapeCross        = w("cross")
            let shapeFieldFit     = w("fieldFit")
            // The encoder columns are raw on the rows (NaN = not scored);
            // normalise them over the pool like the other columns.
            let span = normalised(rows.span, count: n)
            let cross = normalised(rows.cross, count: n)
            let shapeCoOccurrence = w("coOccurrence")
            let shapeTemporal     = w("temporal")
            let shapeGraph        = w("graph")
            let shapePreference   = w("preference")
            // Whether coOccurrence and temporal both steer at the neutral 1.0
            // weight. When they do, the matrix term keeps the unsteered arithmetic
            // order, so the float result does not reassociate; steered, the
            // co-occurrence term is scaled by its own key. The temporal column is
            // read for explanation and never scored: time is not a weight.
            let matrixNeutral = (shapeCoOccurrence == 1.0 && shapeTemporal == 1.0)
            for i in 0..<n {
                let matrixTerm: Float
                if matrixNeutral {
                    let matrixSignal = rows.coOccurrence[i]
                        + GeniusLocusKit.ratingWeight * (i < context.rating.count ? context.rating[i] : 0)
                    matrixTerm = budget.matrix * matrixSignal
                } else {
                    matrixTerm = shapeCoOccurrence * budget.matrix * rows.coOccurrence[i]
                }
                // The structural fingerprint (Hamming, `rows.vector`) and the
                // dense float column each receive HALF the vector budget so
                // together they sum to at most `weights.vector`. The dense half
                // carries the discrimination discount; the Hamming half does
                // not (feature-OR fingerprints are structurally contrastive).
                let pinnedBonus: Float = (i < context.pinned.count && context.pinned[i]) ? agreementBonus : 0
                scores[i] =
                    shapeLocus      * budget.locus           * rows.locus[i] +
                    shapeBM25       * budget.bm25            * rows.bm25[i] +
                    shapeHamming    * budget.vector * 0.5    * rows.vector[i] +
                    context.denseDiscriminationFactor * shapeDense * budget.vector * 0.5 * rows.dense[i] +
                    shapeSpan       * budget.span            * span[i] +
                    shapeCross      * budget.cross           * cross[i] +
                    shapeFieldFit   * budget.fieldFit        * rows.fieldFit[i] +
                    matrixTerm +
                    shapeGraph      * budget.graph           * rows.graph[i] +
                    shapePreference * budget.preference      * rows.preference[i] +
                    // Denominator 5.0: five primary candidate-supply bits
                    // (locus, locusGraph, bm25, vectorHamming, vectorDense).
                    budget.agreement * agreementBonus * Float(rows.sourceMask[i].nonzeroBitCount) / 5.0 +
                    pinnedBonus
            }
        case .raw:
            for i in 0..<n { scores[i] = rows.final[i] }
        case .discriminative:
            for i in 0..<n { scores[i] = context.denseDiscriminationFactor * rows.final[i] }
        case .rrf:
            // Double accumulation in lane order, then one narrowing to Float. The
            // hybrid and corpus-only orders depend on this exact arithmetic. A lane
            // at weight 0 votes for nothing; a negative weight subtracts its rank mass.
            let k = Double(context.parameters["k"] ?? 60)
            var acc = [Double](repeating: 0, count: n)
            for lane in context.rrfLanes {
                let w = Double(context.laneWeight(lane))
                if w == 0 { continue }
                guard let ranks = rows.laneRank[lane] else { continue }
                for i in 0..<n where ranks[i] > 0 {
                    acc[i] += w * (1.0 / (k + Double(ranks[i])))
                }
            }
            for i in 0..<n { scores[i] = Float(acc[i]) }
        case .lexical:
            for i in 0..<n { scores[i] = rows.bm25[i] }
        case .logBlend:
            let penalty = context.parameters["bm25Penalty"] ?? 0.55
            let span = normalised(rows.span, count: n)
            for i in 0..<n {
                let similarity = max(0, rows.vector[i]) + max(0, rows.dense[i]) + span[i]
                scores[i] = Float(Foundation.log(1 + Double(similarity))) - penalty * rows.bm25[i]
            }
        case .rankConsensus:
            let k = context.parameters["k"] ?? 60
            let b5 = context.parameters["bonusTop5"] ?? 0.05
            let b10 = context.parameters["bonusTop10"] ?? 0.02
            let b20 = context.parameters["bonusTop20"] ?? 0.01
            // Lane order is fixed so every call sums in the same order.
            for lane in RecallCandidateBuffer.laneRankKeys {
                guard let ranks = rows.laneRank[lane] else { continue }
                for i in 0..<n where ranks[i] > 0 {
                    let r = ranks[i]
                    scores[i] += 1 / (k + Float(r))
                    if r <= 5 { scores[i] += b5 }
                    if r <= 10 { scores[i] += b10 }
                    if r <= 20 { scores[i] += b20 }
                }
            }
        case .crossRerank:
            // A scored row's logit is lifted above every unscored row's
            // `final` (which is in [0, 1] after step 6) by the offset, so the
            // classifier's verdict decides the head and the incoming order
            // decides the tail. Logits are in a few units either side of 0.
            let offset: Float = 1_000
            for i in 0..<n {
                let logit = rows.cross[i]
                scores[i] = logit.isNaN ? rows.final[i] : offset + logit
            }
        case .logAgreement, .softOr, .softAnd:
            // Double arithmetic in lane order, one narrowing per row, so the fit
            // script's replay agrees with the scorer.
            let p = Double(context.parameters["p"] ?? 2)
            let terms = rankUtilityTerms(rows: rows, parameters: context.parameters)
            for i in 0..<n {
                var total = 0.0
                for term in terms[i] { total += term.weight }
                var acc = 0.0
                switch context.formula {
                case .logAgreement:
                    for term in terms[i] { acc += term.weight / total * Foundation.log(term.utility) }
                    scores[i] = Float(acc)
                case .softOr:
                    for term in terms[i] { acc += term.weight / total * Foundation.pow(term.utility, p) }
                    scores[i] = Float(Foundation.pow(acc, 1 / p))
                default:
                    for term in terms[i] { acc += term.weight / total * Foundation.pow(1 - term.utility, p) }
                    scores[i] = Float(1 - Foundation.pow(acc, 1 / p))
                }
            }
        case .evidence:
            var acc = [Double](repeating: 0, count: n)
            for lane in RecallCandidateBuffer.laneRankKeys {
                let w = context.parameters["w_\(lane)"] ?? 0
                guard w > 0 else { continue }
                let ranks = rows.laneRank[lane]
                for i in 0..<n {
                    let bucket = evidenceBucket(rank: ranks?[i] ?? 0)
                    if let bits = context.parameters["e_\(lane)_\(bucket)"] {
                        acc[i] += Double(w) * Double(bits)
                    }
                }
            }
            for i in 0..<n { scores[i] = Float(acc[i]) }
        }
        return scores
    }
}

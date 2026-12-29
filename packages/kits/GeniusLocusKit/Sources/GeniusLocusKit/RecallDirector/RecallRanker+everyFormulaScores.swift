// RecallRanker+everyFormulaScores.swift — GeniusLocusKit

import Foundation

extension RecallRanker {
    /// Developer mode (ADR-034): every technique scored over the same pool,
    /// each formula under its own resolved parameters (its defaults, the
    /// manifest table, the Shape table), and each row's rank in that
    /// technique's own order (score descending, id ascending, the replay's
    /// tie-break) over the rows in the technique's proposal set: a row outside
    /// the set keeps its score and ranks 0.
    /// The selected formula's order is the one `select` turns into the
    /// returned list; these are the techniques' answers to the same
    /// retrieval, logged beside it so one pass yields every formula's figure.
    /// Pure arithmetic over columns already on the rows: no retrieval, no
    /// inference. Called only when a log is configured.
    static func everyFormulaScores(
        rows: RecallCandidateBuffer, context: RecallRankContext, techniques: [RecallTechnique]
    ) -> [(formula: RecallFormula, scores: [Float], ranks: [Int])] {
        techniques.map { technique in
            var other = context
            other.formula = technique.formula
            other.parameters = technique.parameters
            let scores = score(rows: rows, context: other)
            let order = (0..<rows.count).filter { technique.proposes($0, in: rows) }.sorted {
                scores[$0] != scores[$1] ? scores[$0] > scores[$1] : rows.ids[$0] < rows.ids[$1]
            }
            var ranks = [Int](repeating: 0, count: rows.count)
            for (position, index) in order.enumerated() { ranks[index] = position + 1 }
            return (technique.formula, scores, ranks)
        }
    }
}

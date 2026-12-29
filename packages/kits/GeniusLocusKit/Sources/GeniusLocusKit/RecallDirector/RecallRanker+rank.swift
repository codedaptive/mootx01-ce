// RecallRanker+rank.swift — GeniusLocusKit

import Foundation

extension RecallRanker {
    /// Rank the rows.
    ///
    /// 1. `score`: one score per slot from the context's formula.
    /// 2. `select`: the caller's selector turns the scores into the returned
    ///    order (the unionBest MMR with its tie-window rules; a plain sort with
    ///    the caller's tie-break on the other paths). It receives every slot's
    ///    score and returns slot indices in presentation order.
    /// 3. The recall signal log, when configured: one line per slot, selected
    ///    or not, carrying every column and the slot's final rank (0 when not
    ///    returned), and every technique's score and rank
    ///    (`everyFormulaScores`).
    ///
    /// - Parameter techniques: the techniques the log scores beside the
    ///   selected formula: every formula of the library with its resolved
    ///   parameters and its proposal mask. Read only when the log is configured.
    /// - Returns: the scores per slot and the selected rows in final order.
    static func rank(
        rows: RecallCandidateBuffer,
        context: RecallRankContext,
        techniques: [RecallTechnique],
        select: ([Float]) -> [Int]
    ) -> (scores: [Float], ranked: [RankedRow]) {
        let scores = score(rows: rows, context: context)
        let selected = select(scores)
        var ranked: [RankedRow] = []
        ranked.reserveCapacity(selected.count)
        for (position, index) in selected.enumerated() {
            ranked.append(RankedRow(index: index, id: rows.ids[index], score: scores[index], rank: position + 1))
        }
        #if MOOTX01_DEVELOPER
        if let path = context.logPath {
            writeLog(path: path, rows: rows, scores: scores, ranked: ranked, context: context,
                     everyFormula: everyFormulaScores(rows: rows, context: context, techniques: techniques))
        }
        #endif
        return (scores, ranked)
    }

    #if MOOTX01_DEVELOPER
    // MARK: - Log

    /// The recall signal log: the query header, then one JSON line per slot,
    /// selected or not, so the analysis sees what lost as well as what won.
    /// Written by the Ranker only, after selection, so every scored recall on
    /// every path logs the same columns and the final rank. A write failure
    /// is logged and swallowed.
    private static func writeLog(
        path: String, rows: RecallCandidateBuffer, scores: [Float],
        ranked: [RankedRow], context: RecallRankContext,
        everyFormula: [(formula: RecallFormula, scores: [Float], ranks: [Int])]
    ) {
        var selectedRank: [Int: Int] = [:]
        for row in ranked { selectedRank[row.index] = row.rank }
        var lines: [String] = []
        lines.reserveCapacity(rows.count + 1)
        lines.append(RecallSignalLog.header(
            query: context.query, runID: context.logRunID, formula: context.formula.rawValue,
            scoring: context.scoring.rawValue, pool: rows.count,
            denseFactor: context.denseDiscriminationFactor, parameters: context.parameters,
            budget: context.budget, laneWeight: context.laneWeight,
            formulas: everyFormula.map(\.formula.rawValue)))
        for idx in 0..<rows.count {
            let magnitudes: [(String, Float)] = rows.magnitudes.isEmpty ? []
                : RecallCandidateBuffer.magnitudeKeys.compactMap { key in rows.magnitudes[key].map { (key, $0[idx]) } }
            let id = rows.ids[idx]
            var ranks: [String: Int] = [:]
            for lane in RecallCandidateBuffer.laneRankKeys {
                if let r = rows.laneRank[lane]?[idx], r > 0 { ranks[lane] = r }
            }
            lines.append(RecallSignalLog.line(
                query: context.query, id: id, selectedRank: selectedRank[idx] ?? 0,
                formula: context.formula.rawValue, final: scores[idx], raw: rows.final[idx],
                locus: rows.locus[idx], bm25: rows.bm25[idx], vector: rows.vector[idx],
                dense: rows.dense[idx], span: rows.span[idx], cross: rows.cross[idx],
                fieldFit: rows.fieldFit[idx], coOccurrence: rows.coOccurrence[idx],
                temporal: rows.temporal[idx], graph: rows.graph[idx], preference: rows.preference[idx],
                sourceMask: rows.sourceMask[idx], ranks: ranks,
                denseSignals: context.denseSignals[id] ?? [:], magnitudes: magnitudes,
                formulaScores: everyFormula.map { ($0.formula.rawValue, $0.scores[idx]) },
                formulaRanks: everyFormula.map { ($0.formula.rawValue, $0.ranks[idx]) }))
        }
        RecallSignalLog.append(path: path, lines: lines)
    }
    #endif
}

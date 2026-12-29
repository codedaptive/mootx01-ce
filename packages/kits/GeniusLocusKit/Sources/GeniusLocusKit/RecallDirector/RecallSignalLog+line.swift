// RecallSignalLog+line.swift
//
// The recall signal log (developer mode only); RecallSignalLog.swift's header
// gives the line schema.

#if MOOTX01_DEVELOPER
import Foundation
import MootProductIdentity
import OSLog

extension RecallSignalLog {
    /// One row line. Numbers are printed with six decimals so the output is
    /// byte-stable; a `.nan` span or cross prints as `null` (not
    /// scored); strings are JSON-escaped; `ranks` keys are printed in
    /// `RecallCandidateBuffer.laneRankKeys` order; `magnitudes` prints in
    /// `RecallCandidateBuffer.magnitudeKeys` order, or `null` when empty.
    static func line(query: String, id: String, selectedRank: Int, formula: String, final: Float, raw: Float,
                     locus: Float, bm25: Float, vector: Float, dense: Float,
                     span: Float, cross: Float,
                     fieldFit: Float, coOccurrence: Float, temporal: Float, graph: Float, preference: Float,
                     sourceMask: UInt16, ranks: [String: Int], denseSignals: [String: Float],
                     magnitudes: [(String, Float)],
                     formulaScores: [(String, Float)], formulaRanks: [(String, Int)]) -> String {
        let magnitudeText = magnitudes.isEmpty ? "null"
            : "{" + magnitudes.map { "\(str($0.0)):\(num($0.1))" }.joined(separator: ",") + "}"
        let signals = denseSignals.keys.sorted().map { "\(str($0)):\(num(denseSignals[$0]!))" }.joined(separator: ",")
        let rankText = RecallCandidateBuffer.laneRankKeys.compactMap { lane -> String? in
            guard let r = ranks[lane], r > 0 else { return nil }
            return "\(str(lane)):\(r)"
        }.joined(separator: ",")
        return "{\"query\":\(str(query)),\"id\":\(str(id)),\"selectedRank\":\(selectedRank)"
            + ",\"formula\":\(str(formula)),\"final\":\(num(final)),\"raw\":\(num(raw))"
            + ",\"locus\":\(num(locus)),\"bm25\":\(num(bm25)),\"vector\":\(num(vector)),\"dense\":\(num(dense))"
            + ",\"span\":\(opt(span)),\"cross\":\(opt(cross))"
            + ",\"fieldFit\":\(num(fieldFit)),\"coOccurrence\":\(num(coOccurrence)),\"temporal\":\(num(temporal))"
            + ",\"graph\":\(num(graph)),\"preference\":\(num(preference)),\"sources\":\(sourceMask)"
            + ",\"ranks\":{\(rankText)},\"denseSignals\":{\(signals)},\"magnitudes\":\(magnitudeText)"
            + ",\"formulaScores\":{" + formulaScores.map { "\(str($0.0)):\(num($0.1))" }.joined(separator: ",") + "}"
            + ",\"formulaRanks\":{" + formulaRanks.map { "\(str($0.0)):\($0.1)" }.joined(separator: ",") + "}}"
    }
}
#endif

// RecallSignalLog+header.swift
//
// The recall signal log (developer mode only); RecallSignalLog.swift's header
// gives the line schema.

#if MOOTX01_DEVELOPER
import Foundation
import MootProductIdentity
import OSLog

extension RecallSignalLog {
    /// The query header line (see RecallSignalLog.swift's header comment for the schema).
    static func header(query: String, runID: String?, formula: String, scoring: String, pool: Int,
                       denseFactor: Float, parameters: [String: Float], budget: RecallSignalBudget?,
                       laneWeight: (String) -> Float, formulas: [String]) -> String {
        let params = parameters.keys.sorted().map { "\(str($0)):\(num(parameters[$0]!))" }.joined(separator: ",")
        let budgetText: String
        if let b = budget {
            budgetText = "{\"locus\":\(num(b.locus)),\"bm25\":\(num(b.bm25)),\"vector\":\(num(b.vector))"
                + ",\"span\":\(num(b.span)),\"cross\":\(num(b.cross)),\"fieldFit\":\(num(b.fieldFit))"
                + ",\"matrix\":\(num(b.matrix)),\"graph\":\(num(b.graph)),\"preference\":\(num(b.preference))"
                + ",\"agreement\":\(num(b.agreement))}"
        } else {
            budgetText = "null"
        }
        let weights = laneWeightKeys.map { "\(str($0)):\(num(laneWeight($0)))" }.joined(separator: ",")
        return "{\"kind\":\"query\",\"runId\":\(runID.map(str) ?? "null"),\"query\":\(str(query))"
            + ",\"formula\":\(str(formula)),\"scoring\":\(str(scoring)),\"pool\":\(pool)"
            + ",\"denseFactor\":\(num(denseFactor)),\"parameters\":{\(params)},\"budget\":\(budgetText)"
            + ",\"laneWeights\":{\(weights)},\"formulas\":[\(formulas.map(str).joined(separator: ","))]}"
    }
}
#endif

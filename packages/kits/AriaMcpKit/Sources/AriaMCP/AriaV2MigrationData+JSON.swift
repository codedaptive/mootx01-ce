// AriaV2MigrationData+JSON.swift — the migration-run result's wire object.

import AriaMCPWire
import Foundation
import ServingLib

extension AriaV2MigrationData {
    var json: JSONValue {
        var object: [String: JSONValue] = [
            "reports": .array(reports.map { report in .object([
                "branch_id": .string(AriaV2ArgumentDecoder.canonicalUUID(report.branchID)), "query_count": .integer(Int64(report.queryCount)),
                "recall_overlap": .double(report.recallOverlap), "recall_precision": .double(report.recallPrecision),
                "mean_reciprocal_rank": .double(report.meanReciprocalRank), "not_found_in_branch": .array(report.notFoundInBranch.map(JSONValue.string)),
                "new_in_branch": .array(report.newInBranch.map(JSONValue.string)), "evaluated_at": .string(report.evaluatedAt),
            ]) }),
            "rankings": .array(rankings.map { ranking in .object([
                "branch_id": .string(AriaV2ArgumentDecoder.canonicalUUID(ranking.branchID)), "plan_name": .string(ranking.planName),
                "combined_score": .double(ranking.combinedScore), "recall_overlap": .double(ranking.recallOverlap),
                "mean_reciprocal_rank": .double(ranking.meanReciprocalRank),
            ]) }),
            "disqualified": .array(disqualified.map { row in .object([
                "branch_id": .string(AriaV2ArgumentDecoder.canonicalUUID(row.branchID)), "plan_name": .string(row.planName),
                "lost_concepts": .array(row.lostConcepts.map(JSONValue.string)),
            ]) }),
        ]
        if let winnerBranchID { object["winner_branch_id"] = .string(AriaV2ArgumentDecoder.canonicalUUID(winnerBranchID)) }
        if let winnerPlanName { object["winner_plan_name"] = .string(winnerPlanName) }
        return .object(object)
    }
}

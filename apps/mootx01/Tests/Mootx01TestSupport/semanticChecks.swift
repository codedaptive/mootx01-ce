// semanticChecks.swift: the one function `semanticChecks`, 165 lines, kept whole: dividing its body would be a logic edit.

import Foundation
import CoreFoundation

// MARK: - Semantic checks (port of verify_contract.py:semantic_checks)

/// Apply cross-field invariants to a LIVE daemon response.
///
/// `method` is the endpoint name; `args` is what was sent; `response` is what
/// the daemon returned (already shape-validated). `digest` is the
/// fixture-bundle digest used for identity checks.
///
/// - Throws: `ShapeValidationError.invalidPrimitive` when an invariant fails.
public func semanticChecks(
    method: String,
    args: [String: Any],
    response: [String: Any],
    digest: String
) throws {
    switch method {

    case "moot_community_contract_identity":
        guard
            (response["contractID"] as? String) == "com.simple-machines.mootx01.community",
            (response["contractVersion"] as? String) == "1.4.0",
            (response["fixtureDigest"] as? String) == digest
        else {
            throw ShapeValidationError.invalidPrimitive(
                path: "identity",
                detail: "contractID/contractVersion/fixtureDigest mismatch"
            )
        }

    case "moot_community_capture_choices":
        guard
            let destinations = response["destinations"] as? [[String: Any]],
            let sensitivities = response["sensitivities"] as? [String],
            let defaultPolicy = response["defaultPolicy"] as? [String: Any],
            let defaultDest = defaultPolicy["destinationID"] as? String,
            let defaultSens = defaultPolicy["sensitivity"] as? String
        else { break }
        let destIDs = Set(destinations.compactMap { $0["id"] as? String })
        guard destIDs.contains(defaultDest) else {
            throw ShapeValidationError.invalidPrimitive(
                path: "captureChoices.defaultPolicy.destinationID",
                detail: "default destination is not in the offered destinations"
            )
        }
        guard sensitivities.contains(defaultSens) else {
            throw ShapeValidationError.invalidPrimitive(
                path: "captureChoices.defaultPolicy.sensitivity",
                detail: "default sensitivity is not in offered sensitivities"
            )
        }
        if let lanEligible = defaultPolicy["lanEligible"] as? Bool,
           let exportEligible = defaultPolicy["exportEligible"] as? Bool,
           lanEligible && !exportEligible {
            throw ShapeValidationError.invalidPrimitive(
                path: "captureChoices.defaultPolicy",
                detail: "LAN eligibility cannot widen export-ineligible default"
            )
        }

    case "moot_community_capture":
        if let outcome = response["outcome"] as? String, outcome == "applied",
           let effective = response["effectivePolicy"] as? [String: Any],
           let lanEligible = effective["lanEligible"] as? Bool,
           let exportEligible = effective["exportEligible"] as? Bool,
           lanEligible && !exportEligible {
            throw ShapeValidationError.invalidPrimitive(
                path: "captureOutcome.effectivePolicy",
                detail: "effective LAN eligibility cannot widen export-ineligible material"
            )
        }

    case "moot_community_review_dashboard":
        guard let modes = response["modes"] as? [[String: Any]] else { break }
        let kinds = modes.compactMap { $0["kind"] as? String }.sorted()
        guard kinds == ["endOfDay", "morning", "weekly"] else {
            throw ShapeValidationError.invalidPrimitive(
                path: "reviewDashboard.modes",
                detail: "dashboard must contain every mode exactly once: got \(kinds)"
            )
        }

    case "moot_community_review_session":
        if let outcome = response["outcome"] as? String, outcome == "session",
           let session = response["session"] as? [String: Any],
           let sessionKind = session["kind"] as? String,
           let requestKind = args["kind"] as? String,
           sessionKind != requestKind {
            throw ShapeValidationError.invalidPrimitive(
                path: "reviewSession.session.kind",
                detail: "session kind '\(sessionKind)' differs from request kind '\(requestKind)'"
            )
        }

    case "moot_community_review_complete":
        if let outcome = response["outcome"] as? String, outcome == "completed",
           let receipt = response["receipt"] as? [String: Any],
           let receiptSession = receipt["sessionID"] as? String,
           let requestSession = args["sessionID"] as? String,
           receiptSession != requestSession {
            throw ShapeValidationError.invalidPrimitive(
                path: "reviewComplete.receipt.sessionID",
                detail: "receipt sessionID differs from request"
            )
        }

    case "moot_community_obsidian_status":
        let hasCheckpoint = response["checkpointAt"] != nil
        let hasRecordCount = response["recordCount"] != nil
        guard hasCheckpoint == hasRecordCount else {
            throw ShapeValidationError.invalidPrimitive(
                path: "obsidianStatus",
                detail: "checkpointAt and recordCount must appear together"
            )
        }
        if let state = response["state"] as? String, state == "synchronizing" {
            let hasPending = response["pendingCount"] != nil
            let hasTotal   = response["totalCount"] != nil
            guard hasPending == hasTotal else {
                throw ShapeValidationError.invalidPrimitive(
                    path: "obsidianStatus.synchronizing",
                    detail: "pendingCount and totalCount must appear together"
                )
            }
            if let pending = response["pendingCount"] as? Int,
               let total   = response["totalCount"] as? Int,
               pending > total {
                throw ShapeValidationError.invalidPrimitive(
                    path: "obsidianStatus.synchronizing",
                    detail: "pendingCount \(pending) exceeds totalCount \(total)"
                )
            }
        }

    case "moot_community_transfer_job_status":
        if let outcome = response["outcome"] as? String, outcome == "status",
           let jobID = response["jobID"] as? String,
           let requestJobID = args["jobID"] as? String,
           jobID != requestJobID {
            throw ShapeValidationError.invalidPrimitive(
                path: "jobStatus.jobID",
                detail: "returned job identity differs from query"
            )
        }
        if let outcome = response["outcome"] as? String, outcome == "status",
           let jobState = response["jobState"] as? [String: Any],
           let state = jobState["state"] as? String, state == "running",
           let processed = jobState["processed"] as? Int,
           let total = jobState["total"] as? Int,
           processed > total {
            throw ShapeValidationError.invalidPrimitive(
                path: "jobStatus.jobState",
                detail: "processed \(processed) exceeds total \(total)"
            )
        }

    default:
        // No semantic checks for this method.
        break
    }

    // Transfer plan invariant: applies to any response that contains a "plan" dict.
    if let plan = response["plan"] as? [String: Any],
       let candidateCount = plan["candidateCount"] as? Int,
       let estimatedCount = plan["estimatedTransferCount"] as? Int,
       let exclusionCount = plan["policyExclusionCount"] as? Int {
        guard estimatedCount + exclusionCount <= candidateCount else {
            throw ShapeValidationError.invalidPrimitive(
                path: "plan",
                detail: "estimatedTransferCount + policyExclusionCount > candidateCount"
            )
        }
    }
}

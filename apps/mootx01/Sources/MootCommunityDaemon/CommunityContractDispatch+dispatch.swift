// CommunityContractDispatch+dispatch.swift
// One function of 164 lines, kept whole under the small-files conversion's no-logic-change rule.
// Routes one community tool call to its family (CommunityContractDispatch.dispatch(name:arguments:recallPolicy:)).

import AriaMCP
import Foundation
import ServingLib

extension CommunityContractDispatch {
    /// Dispatch one community tool call.
    ///
    /// Fail-closed routing:
    ///   - Unknown tool name → `methodNotFound`.
    ///   - Known tool with unexpected argument fields → `invalidParams`.
    ///   - Estate tools without a lifecycle coordinator → `blocked{daemon-blocked}`.
    ///   - Review tools without a review coordinator → `blocked{daemon-blocked}`.
    ///
    /// `recallPolicy` is the caller's real unlock, supplied by the verified
    /// dispatcher (never by the arguments). The review family reads,
    /// tombstones and keeps its sessions under it (`CommunityReviewUnlock`).
    /// The other families ignore it: the transfer family, for one,
    /// reads at a fixed `.secret` ceiling. Bringing them under the caller's
    /// unlock is left to the community-tool audit.
    public func dispatch(name: String, arguments: JSONValue, recallPolicy: FirstPartyRecallPolicy) async throws -> JSONValue {
        let unlock = CommunityReviewUnlock(recallPolicy)
        switch name {
        case "moot_community_contract_identity":
            // Fail-closed: any field in the arguments object is unknown.
            // The contract specifies Empty arguments; extra fields fail closed.
            if case .object(let fields) = arguments, !fields.isEmpty {
                throw JSONRPCError(
                    code: JSONRPCErrorCode.invalidParams,
                    message: "moot_community_contract_identity takes no arguments"
                )
            }
            return contractIdentityResponse()

        case "moot_community_estate_inspect":
            try validateEmpty(arguments, tool: "moot_community_estate_inspect")
            return await estateInspect()

        case "moot_community_estate_create":
            let name = try parseName(arguments, tool: "moot_community_estate_create")
            return await estateCreate(name: name)

        case "moot_community_estate_open":
            let estateID = try parseEstateID(arguments, tool: "moot_community_estate_open")
            return await estateOpen(estateID: estateID)

        case "moot_community_estate_migrate":
            let planID = try parsePlanID(arguments, tool: "moot_community_estate_migrate")
            return await estateMigrate(planID: planID)

        case "moot_community_estate_recover":
            let choiceID = try parseChoiceID(arguments, tool: "moot_community_estate_recover")
            return await estateRecover(choiceID: choiceID)

        case "moot_community_estate_cancel":
            let operationID = try parseOperationID(arguments, tool: "moot_community_estate_cancel")
            return await estateCancel(operationID: operationID)

        case "moot_community_capture_choices":
            // Empty arguments — any field is unknown.
            try validateEmpty(arguments, tool: "moot_community_capture_choices")
            return await captureChoices()

        case "moot_community_capture":
            let captureArgs = try parseCaptureArguments(arguments)
            return await captureRecord(arguments: captureArgs)

        // ── Review-family (CORE-05) ─────────────────────────────────
        case "moot_community_review_dashboard":
            try validateEmpty(arguments, tool: "moot_community_review_dashboard")
            return await reviewDashboard(unlock: unlock)

        case "moot_community_review_session":
            let kind = try parseReviewKind(arguments, tool: "moot_community_review_session")
            return await reviewSession(kind: kind, unlock: unlock)

        case "moot_community_review_apply":
            let (actionID, sessionID) = try parseReviewActionArguments(arguments, tool: "moot_community_review_apply")
            return await reviewApply(actionID: actionID, sessionID: sessionID, unlock: unlock)

        case "moot_community_review_reverse":
            let (actionID, sessionID) = try parseReviewActionArguments(arguments, tool: "moot_community_review_reverse")
            return await reviewReverse(actionID: actionID, sessionID: sessionID, unlock: unlock)

        case "moot_community_review_resolve_duplicate":
            let (groupID, choiceID, sessionID) = try parseDuplicateResolutionArguments(arguments)
            return await reviewResolveDuplicate(groupID: groupID, choiceID: choiceID, sessionID: sessionID, unlock: unlock)

        case "moot_community_review_complete":
            let sessionID = try parseSessionID(arguments, tool: "moot_community_review_complete")
            return await reviewComplete(sessionID: sessionID, unlock: unlock)

        // ── Obsidian-family (CORE-06) ───────────────────────────────
        case "moot_community_obsidian_status":
            try validateEmpty(arguments, tool: "moot_community_obsidian_status")
            return await obsidianStatus()

        case "moot_community_obsidian_authorization":
            try validateEmpty(arguments, tool: "moot_community_obsidian_authorization")
            return await obsidianAuthorization()

        case "moot_community_obsidian_select_vault":
            let (bookmark, displayName) = try parseVaultSelectionArguments(arguments)
            return await obsidianSelectVault(bookmark: bookmark, displayName: displayName)

        case "moot_community_obsidian_enable":
            try validateEmpty(arguments, tool: "moot_community_obsidian_enable")
            return await obsidianEnable()

        case "moot_community_obsidian_disable":
            try validateEmpty(arguments, tool: "moot_community_obsidian_disable")
            return await obsidianDisable()

        case "moot_community_obsidian_retry":
            try validateEmpty(arguments, tool: "moot_community_obsidian_retry")
            return await obsidianRetry()

        // ── Transfer-family (CORE-07) ───────────────────────────────

        case "moot_community_transfer_import_source":
            let (bookmark, displayName) = try parseTransferSourceArguments(arguments)
            return await transferImportSource(bookmark: bookmark, displayName: displayName)

        case "moot_community_transfer_import_plan":
            let bookmark = try parseTransferPlanArguments(arguments)
            return await transferImportPlan(bookmark: bookmark)

        case "moot_community_transfer_import_execute":
            let planToken = try parsePlanTokenArguments(arguments, tool: "moot_community_transfer_import_execute")
            return await transferImportExecute(planToken: planToken)

        case "moot_community_transfer_export_destination":
            let (bookmark, fileName) = try parseTransferDestinationArguments(arguments)
            return await transferExportDestination(bookmark: bookmark, fileName: fileName)

        case "moot_community_transfer_export_scopes":
            try validateEmpty(arguments, tool: "moot_community_transfer_export_scopes")
            return await transferExportScopes()

        case "moot_community_transfer_export_plan":
            let (bookmark, fileName, scopeToken) = try parseTransferExportPlanArguments(arguments)
            return await transferExportPlan(bookmark: bookmark, fileName: fileName, scopeToken: scopeToken)

        case "moot_community_transfer_export_execute":
            let planToken = try parsePlanTokenArguments(arguments, tool: "moot_community_transfer_export_execute")
            return await transferExportExecute(planToken: planToken)

        case "moot_community_transfer_job_status":
            let jobID = try parseJobIDArguments(arguments, tool: "moot_community_transfer_job_status")
            return await transferJobStatus(jobID: jobID)

        case "moot_community_transfer_job_cancel":
            let jobID = try parseJobIDArguments(arguments, tool: "moot_community_transfer_job_cancel")
            return await transferJobCancel(jobID: jobID)

        // ── LAN-family (CORE-08) ────────────────────────────────────

        case "moot_community_lan_status":
            try validateEmpty(arguments, tool: "moot_community_lan_status")
            return await lanStatus()

        case "moot_community_lan_policy":
            try validateEmpty(arguments, tool: "moot_community_lan_policy")
            return await lanPolicy()

        case "moot_community_lan_start":
            try validateEmpty(arguments, tool: "moot_community_lan_start")
            return await lanStart()

        case "moot_community_lan_stop":
            try validateEmpty(arguments, tool: "moot_community_lan_stop")
            return await lanStop()

        case "moot_community_lan_refresh_eligibility":
            try validateEmpty(arguments, tool: "moot_community_lan_refresh_eligibility")
            return await lanRefreshEligibility()

        default:
            throw JSONRPCError(
                code: JSONRPCErrorCode.methodNotFound,
                message: "Method not found: \(name)"
            )
        }
    }
}

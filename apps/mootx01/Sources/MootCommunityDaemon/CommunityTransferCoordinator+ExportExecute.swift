// CommunityTransferCoordinator+ExportExecute.swift
// The export_execute endpoint: submits a background export job for a fresh plan.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import VaultKit
import ServingLib

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Transfer")

extension CommunityTransferCoordinator {
    // MARK: - moot_community_transfer_export_execute

    /// Execute an export job bound to a prior plan.
    ///
    /// Exact retry idempotency: same planToken after job submission returns
    /// `submitted{same jobID}` without re-exporting.
    ///
    /// Returns:
    ///   submitted{jobID}     — job accepted.
    ///   denied{plan-stale}   — estate changed since plan time.
    ///   denied{policy-refused} — executionPermitted was false.
    ///   failed{reason}       — planToken not found or unexpected error.
    ///
    /// A destination that is no longer a real directory fails the job with
    /// failed{permission-revoked}, seen through jobStatus.
    ///
    /// - Parameter now: the dispatch's instant (GENIUSLOCUSKIT_SPEC I-8); the
    ///   estate recall, the job's `created` stamp and the background job
    ///   run at it.
    public func exportExecute(planToken: String, now: Date) async -> JSONValue {
        // Exact retry: reuse existing job for this planToken.
        if let existingID = existingJobID(for: planToken) {
            log.info("exportExecute: exact retry — reusing jobID \(existingID, privacy: .public)")
            return TransferExecutionOutcome.submitted(jobID: existingID).toJSONValue()
        }

        // Look up the in-memory plan.
        guard let planUUID = extractPlanUUID(planToken) else {
            log.error("exportExecute: malformed planToken — cannot extract UUID")
            return TransferExecutionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }
        guard let plan = plans[planUUID] else {
            // Plan not found in memory: the coordinator restarted and all in-memory
            // plans were cleared, or the token refers to a plan from a previous
            // coordinator instance. Return plan-stale — the honest, distinguishable
            // response that tells the caller to re-plan before executing.
            log.info("exportExecute: planToken not found in active plans — returning plan-stale")
            return TransferExecutionOutcome.denied(reason: "plan-stale").toJSONValue()
        }

        guard plan.executionPermitted else {
            return TransferExecutionOutcome.denied(reason: "policy-refused").toJSONValue()
        }

        // Verify estate fingerprint.
        do {
            let currentOccupied = try await occupiedLineageSet(now: now)
            let currentFP = estateFingerprint(occupied: currentOccupied)
            let planFP = extractPlanFingerprint(planToken)
            guard planFP == currentFP else {
                return TransferExecutionOutcome.denied(reason: "plan-stale").toJSONValue()
            }
        } catch {
            return TransferExecutionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        guard let dirURL = plan.destDirURL, let fileName = plan.destFileName,
              let scopeToken = plan.scopeToken else {
            return TransferExecutionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        // Create job in queued state.
        let jobID = UUID().uuidString.lowercased()
        let job = PersistedJob(
            kind: "export",
            planToken: planToken,
            stateKind: "queued",
            created: isoNow(now),
            sourceURL: nil,
            destURL: dirURL.absoluteString,
            destFileName: fileName,
            scopeToken: scopeToken
        )
        jobs[jobID] = job
        cancelFlags[jobID] = false
        saveJobs()

        let capturedKit = kit
        let capturedHandle = handle
        Task { [weak self] in
            guard let self else { return }
            await self.runExportJob(
                jobID: jobID,
                dirURL: dirURL,
                fileName: fileName,
                scopeToken: scopeToken,
                kit: capturedKit,
                handle: capturedHandle,
                now: now
            )
        }

        log.info("exportExecute: submitted jobID=\(jobID, privacy: .public)")
        return TransferExecutionOutcome.submitted(jobID: jobID).toJSONValue()
    }
}

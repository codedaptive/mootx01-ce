// CommunityTransferCoordinator+ImportExecute.swift
// The import_execute endpoint: submits a background import job for a fresh plan.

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
    // MARK: - moot_community_transfer_import_execute

    /// Execute an import job bound to a prior plan.
    ///
    /// Verifies the planToken is fresh (estate fingerprint unchanged since plan
    /// time) and that executionPermitted was true in the plan. Submits a
    /// background job that runs JsonImportBridge over the recognized records.
    ///
    /// Exact retry idempotency: calling with the same planToken after the job
    /// was submitted returns `submitted{same jobID}` without starting a new job.
    ///
    /// Returns:
    ///   submitted{jobID} — job accepted (new or existing).
    ///   denied{plan-stale} — estate changed since plan time.
    ///   denied{policy-refused} — executionPermitted was false.
    ///   failed{reason} — planToken not found or unexpected error.
    ///
    /// - Parameter now: the dispatch's instant (GENIUSLOCUSKIT_SPEC I-8); the
    ///   estate recall, the job's `created` stamp and the background job
    ///   run at it.
    public func importExecute(planToken: String, now: Date) async -> JSONValue {
        // Exact retry: if a job with this planToken already exists, return
        // submitted{same jobID} without creating a new job.
        if jobs.values.contains(where: { $0.planToken == planToken }) {
            log.info("importExecute: exact retry — reusing jobID for planToken")
            return TransferExecutionOutcome.submitted(jobID: existingJobID(for: planToken)!).toJSONValue()
        }

        // Split planToken into UUID + fingerprint.
        guard let planUUID = extractPlanUUID(planToken) else {
            log.error("importExecute: malformed planToken — cannot extract UUID")
            return TransferExecutionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }
        guard let plan = plans[planUUID] else {
            // Plan not found in memory: either the coordinator restarted (plans are
            // in-memory only and do not survive restart) or the token is stale.
            // Return plan-stale rather than unexpected-failure — the honest response
            // is that the plan no longer exists and the caller must re-plan.
            log.info("importExecute: planToken not found in active plans — returning plan-stale")
            return TransferExecutionOutcome.denied(reason: "plan-stale").toJSONValue()
        }

        // Guard: execution must be permitted.
        guard plan.executionPermitted else {
            return TransferExecutionOutcome.denied(reason: "policy-refused").toJSONValue()
        }

        // Guard: verify estate fingerprint matches plan-time fingerprint.
        do {
            let currentOccupied = try await occupiedLineageSet(now: now)
            let currentFingerprint = estateFingerprint(occupied: currentOccupied)
            let planFingerprint = extractPlanFingerprint(planToken)
            guard planFingerprint == currentFingerprint else {
                log.info("importExecute: plan-stale — estate changed since plan time")
                return TransferExecutionOutcome.denied(reason: "plan-stale").toJSONValue()
            }
        } catch {
            log.error("importExecute: fingerprint check failed: \(error, privacy: .public)")
            return TransferExecutionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }

        // Create job in queued state.
        guard let sourceURL = plan.sourceURL else {
            return TransferExecutionOutcome.failed(reason: "unexpected-failure").toJSONValue()
        }
        let jobID = UUID().uuidString.lowercased()
        let job = PersistedJob(
            kind: "import",
            planToken: planToken,
            stateKind: "queued",
            created: isoNow(now),
            sourceURL: sourceURL.absoluteString,
            destURL: nil,
            destFileName: nil,
            scopeToken: nil
        )
        jobs[jobID] = job
        cancelFlags[jobID] = false
        saveJobs()

        // Launch background task for actual import.
        let capturedKit = kit
        let capturedHandle = handle
        let capturedEstimated = plan.estimatedTransferCount
        Task { [weak self] in
            guard let self else { return }
            await self.runImportJob(
                jobID: jobID,
                sourceURL: sourceURL,
                estimated: capturedEstimated,
                kit: capturedKit,
                handle: capturedHandle,
                now: now
            )
        }

        log.info("importExecute: submitted jobID=\(jobID, privacy: .public)")
        return TransferExecutionOutcome.submitted(jobID: jobID).toJSONValue()
    }
}

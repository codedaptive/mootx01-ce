// CommunityTransferCoordinator+Jobs.swift
// The job_status and job_cancel endpoints.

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
    // MARK: - moot_community_transfer_job_status

    /// Return the current state of a job.
    ///
    /// jobID echo invariant: the jobID in the response equals the jobID in the
    /// request. Job states survive coordinator restarts (loaded from sidecar); a
    /// job stored as running is answered as waiting{job-interrupted}.
    ///
    /// Returns:
    ///   status{jobID, jobState} — job found.
    ///   notFound                — no job with this jobID.
    ///   failed{reason}          — unexpected error.
    public func jobStatus(jobID: String) async -> JSONValue {
        guard let job = jobs[jobID] else {
            return JobStatusOutcome.notFound.toJSONValue()
        }
        let state = job.jobState()
        return JobStatusOutcome.status(jobID: jobID, jobState: state).toJSONValue()
    }

    // MARK: - moot_community_transfer_job_cancel

    /// Cancel a job.
    ///
    /// If the job is queued, running or waiting, sets the cancellation flag.
    /// A queued job is cancelled at once. An executing Task checks the flag
    /// only before and after the bridge call, persisting the appropriate
    /// CancellationStage. A waiting job has no Task: it answers
    /// cancelled{beforeCommit} as a running job does, and its record stays
    /// waiting.
    ///
    /// Returns:
    ///   cancelled{stage} — job cancelled (stage depends on progress).
    ///   notFound         — no job with this jobID.
    ///   alreadyComplete  — job is in a terminal state (completed/failed).
    ///   failed{reason}   — unexpected error.
    public func jobCancel(jobID: String) async -> JSONValue {
        guard let job = jobs[jobID] else {
            return JobCancelOutcome.notFound.toJSONValue()
        }
        // Terminal states cannot be cancelled.
        if job.stateKind == "completed" || job.stateKind == "failed" {
            return JobCancelOutcome.alreadyComplete.toJSONValue()
        }
        if job.stateKind == "cancelled" {
            // Already cancelled — reconstruct the stage from the sidecar.
            let stage = job.jobState()
            if case .cancelled(let s) = stage {
                return JobCancelOutcome.cancelled(stage: s).toJSONValue()
            }
            return JobCancelOutcome.alreadyComplete.toJSONValue()
        }
        // Set cancellation flag — the executing Task will pick it up.
        cancelFlags[jobID] = true
        // If the job is still queued (Task has not started), transition immediately.
        if job.stateKind == "queued" {
            var updated = job
            updated.stateKind = "cancelled"
            updated.cancelStage = "beforeCommit"
            jobs[jobID] = updated
            saveJobs()
            log.info("jobCancel: queued job cancelled before commit: \(jobID, privacy: .public)")
            return JobCancelOutcome.cancelled(stage: .beforeCommit).toJSONValue()
        }
        // Job is running or waiting. A running job cancels when the Task next
        // reads the flag (before or after the bridge call); a waiting job has no Task to pick up the flag.
        // Return cancelled{beforeCommit} optimistically; the Task will update to
        // the correct stage (beforeCommit or afterCommit) when it terminates.
        // The sidecar update happens asynchronously in the Task.
        log.info("jobCancel: running job cancel requested: \(jobID, privacy: .public)")
        return JobCancelOutcome.cancelled(stage: .beforeCommit).toJSONValue()
    }
}

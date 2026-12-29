// CommunityTransferCoordinator+JobPersistence.swift
// Job state transitions and the atomic transfer-jobs.json sidecar load and save.

import CryptoKit
import Foundation
import MootProductIdentity
import OSLog
import AriaMCP
import GeniusLocusKit
import LocusKit
import VaultKit

private let log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "MootCommunityDaemon.Transfer")

extension CommunityTransferCoordinator {
    // MARK: - Job state helpers (actor-isolated)

    func updateJobState(
        jobID: String,
        stateKind: String,
        processed: Int? = nil,
        total: Int? = nil
    ) {
        guard var job = jobs[jobID] else { return }
        job.stateKind = stateKind
        job.processed = processed
        job.total = total
        jobs[jobID] = job
        saveJobs()
    }

    func finishJobCompleted(jobID: String, counts: TransferCounts, receipt: String) {
        guard var job = jobs[jobID] else { return }
        job.stateKind = "completed"
        job.countsTransferred = counts.transferred
        job.countsSkipped = counts.skipped
        job.countsConflicted = counts.conflicted
        job.countsExcluded = counts.excluded
        job.countsFailed = counts.failed
        job.receipt = receipt
        jobs[jobID] = job
        saveJobs()
    }

    func finishJobFailed(jobID: String, reason: String, partial: TransferCounts?) {
        guard var job = jobs[jobID] else { return }
        job.stateKind = "failed"
        job.failedReason = reason
        if let p = partial {
            job.countsTransferred = p.transferred
            job.countsSkipped = p.skipped
            job.countsConflicted = p.conflicted
            job.countsExcluded = p.excluded
            job.countsFailed = p.failed
        }
        jobs[jobID] = job
        saveJobs()
    }

    func finishJobCancelled(jobID: String, stage: String, counts: TransferCounts?) {
        guard var job = jobs[jobID] else { return }
        job.stateKind = "cancelled"
        job.cancelStage = stage
        job.cancelTransferred = counts?.transferred
        job.cancelSkipped = counts?.skipped
        job.cancelConflicted = counts?.conflicted
        job.cancelExcluded = counts?.excluded
        job.cancelFailed = counts?.failed
        jobs[jobID] = job
        saveJobs()
    }

    // MARK: - Sidecar persistence

    /// Load jobs from the sidecar. Returns empty dict on any error.
    ///
    /// A job stored as running comes back waiting{job-interrupted} with no
    /// progress: its Task died with the daemon that ran it. The sidecar is not
    /// rewritten here; the next saveJobs persists the waiting record.
    static func loadJobs(at layoutURL: URL) -> [String: PersistedJob] {
        let url = layoutURL.appendingPathComponent("transfer-jobs.json")
        guard let data = try? Data(contentsOf: url),
              let sidecar = try? JSONDecoder().decode(JobSidecar.self, from: data) else {
            return [:]
        }
        return sidecar.jobs.mapValues { job in
            guard job.stateKind == "running" else { return job }
            var interrupted = job
            interrupted.stateKind = "waiting"
            interrupted.waitingReason = "job-interrupted"
            interrupted.processed = nil
            interrupted.total = nil
            return interrupted
        }
    }

    /// Write jobs to the sidecar atomically (write to .tmp, then rename).
    func saveJobs() {
        var sidecar = JobSidecar()
        sidecar.jobs = jobs
        let encoder = JSONEncoder()
        encoder.outputFormatting = .prettyPrinted
        guard let data = try? encoder.encode(sidecar) else {
            log.error("saveJobs: JSON encoding failed")
            return
        }
        // Atomic write: Data.write(to:options:.atomic) writes to a temp file
        // and renames, which is crash-safe (the kernel guarantees atomicity
        // of the rename syscall on APFS).
        let url = jobsURL
        try? data.write(to: url, options: .atomic)
    }
}

// CommunityTransferCoordinator+ImportJob.swift
// The background import job.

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
    // MARK: - Background job: import

    /// Execute an import job. Runs asynchronously after importExecute returns,
    /// at `now`, the execute's dispatch instant (GENIUSLOCUSKIT_SPEC I-8): the
    /// seed import runs at it.
    func runImportJob(
        jobID: String,
        sourceURL: URL,
        estimated: Int,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date
    ) async {
        updateJobState(jobID: jobID, stateKind: "running", total: estimated)
        // Check cancellation before doing any estate work.
        if cancelFlags[jobID] == true {
            finishJobCancelled(jobID: jobID, stage: "beforeCommit", counts: nil)
            return
        }

        do {
            let bridge = JsonImportBridge(kit: kit, limits: .default)
            // Progress callback. Currently a no-op: the sidecar is not updated per record.
            let progress: VaultProgress = { [weak self] processed, total in
                guard self != nil else { return }
                // VaultProgress is @Sendable; can't call actor methods directly.
                // The update is not strictly required for the cancel check,
                // which the Task reads only before and after the bridge call.
            }
            let report = try await bridge.importSeed(
                at: sourceURL,
                into: handle,
                defaultWing: nil,
                now: now,
                progress: progress
            )
            // Check cancellation after completion (afterCommit semantics).
            if cancelFlags[jobID] == true {
                let counts = TransferCounts(
                    transferred: report.drawersWritten,
                    skipped: report.drawersAlreadyPresent,
                    conflicted: 0,
                    excluded: 0,
                    failed: 0
                )
                finishJobCancelled(jobID: jobID, stage: "afterCommit", counts: counts)
                return
            }
            let counts = TransferCounts(
                transferred: report.drawersWritten,
                skipped: report.drawersAlreadyPresent,
                conflicted: 0,
                excluded: 0,
                failed: 0
            )
            let receipt = "import-\(jobID)-\(report.drawersWritten)"
            finishJobCompleted(jobID: jobID, counts: counts, receipt: receipt)
            log.info("runImportJob: completed jobID=\(jobID, privacy: .public) written=\(report.drawersWritten, privacy: .public)")
        } catch {
            log.error("runImportJob: failed jobID=\(jobID, privacy: .public): \(error, privacy: .public)")
            finishJobFailed(jobID: jobID, reason: "unexpected-failure", partial: nil)
        }
    }
}

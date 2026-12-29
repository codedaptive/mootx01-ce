// CommunityTransferCoordinator+ExportJob.swift
// The background export job.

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
    // MARK: - Background job: export

    /// Execute an export job. Runs asynchronously after exportExecute returns,
    /// at `now`, the execute's dispatch instant (GENIUSLOCUSKIT_SPEC I-8): the
    /// vault export runs at it.
    ///
    /// Ends failed{destination-exists} when an entry of any kind is at the
    /// destination when the job runs, or when VaultKit's write meets an entry
    /// made after that check, a symlink (live or broken), file or directory
    /// (`VaultKitError.exportTargetExists`). Any other error ends
    /// failed{unexpected-failure}.
    func runExportJob(
        jobID: String,
        dirURL: URL,
        fileName: String,
        scopeToken: String,
        kit: GeniusLocusKit,
        handle: EstateHandle,
        now: Date
    ) async {
        updateJobState(jobID: jobID, stateKind: "running")
        if cancelFlags[jobID] == true {
            finishJobCancelled(jobID: jobID, stage: "beforeCommit", counts: nil)
            return
        }

        do {
            guard let exportScope = resolveScope(token: scopeToken) else {
                finishJobFailed(jobID: jobID, reason: "policy-refused", partial: nil)
                return
            }
            // Re-validate fileName at execute time. The plan validated it, but the
            // execute path re-checks as a defence-in-depth measure — plan and execute are
            // separate call paths and the fileName comes from stored plan state.
            if let deniedReason = validateFileName(fileName, relativeTo: dirURL) {
                log.error("runExportJob: fileName validation failed at execute — \(deniedReason, privacy: .public)")
                finishJobFailed(jobID: jobID, reason: deniedReason, partial: nil)
                return
            }
            if !isRealExportDirectory(dirURL) {
                log.error("runExportJob: destination is no longer a real directory jobID=\(jobID, privacy: .public)")
                finishJobFailed(jobID: jobID, reason: "permission-revoked", partial: nil)
                return
            }
            let destFileURL = dirURL.appendingPathComponent(fileName)
            // An entry found here is never removed or replaced.
            if exportEntryExists(at: destFileURL) {
                log.error("runExportJob: destination-exists jobID=\(jobID, privacy: .public)")
                finishJobFailed(jobID: jobID, reason: "destination-exists", partial: nil)
                return
            }
            // Use ExchangeAdapter for JSON output (not ObsidianAdapter/Markdown).
            // VaultBridge.export applies privacy-tier rules and writes the audit receipt.
            let vaultBridge = VaultBridge(kit: kit, adapter: ExchangeAdapter())
            let report = try await vaultBridge.export(
                estate: handle,
                to: destFileURL,
                scope: exportScope,
                now: now
            )
            // Check cancellation after write (afterCommit semantics).
            if cancelFlags[jobID] == true {
                let counts = TransferCounts(
                    transferred: report.notesExported,
                    skipped: 0,
                    conflicted: 0,
                    excluded: report.excludedSecretTier + report.excludedPrivateTier,
                    failed: 0
                )
                finishJobCancelled(jobID: jobID, stage: "afterCommit", counts: counts)
                return
            }
            let counts = TransferCounts(
                transferred: report.notesExported,
                skipped: 0,
                conflicted: 0,
                excluded: report.excludedSecretTier + report.excludedPrivateTier,
                failed: 0
            )
            let receipt = "export-\(jobID)-\(report.notesExported)"
            finishJobCompleted(jobID: jobID, counts: counts, receipt: receipt)
            log.info("runExportJob: completed jobID=\(jobID, privacy: .public) exported=\(report.notesExported, privacy: .public)")
        } catch {
            log.error("runExportJob: failed jobID=\(jobID, privacy: .public): \(error, privacy: .public)")
            finishJobFailed(jobID: jobID, reason: exportJobFailureReason(for: error), partial: nil)
        }
    }
}

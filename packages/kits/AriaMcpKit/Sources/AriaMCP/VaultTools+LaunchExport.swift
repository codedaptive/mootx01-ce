// VaultTools+LaunchExport.swift
// The asynchronous vault export launch.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib
import VaultKit

extension VaultTools {

    /// Starts the real asynchronous export and returns the registry-minted job
    /// identity for the selected v2 data-mobility provider.
    static func launchExport(
        kit: GeniusLocusKit, handle: EstateHandle, vaultURL: URL,
        scope: VaultExportScope = .exportable,
        jobRegistry: VaultJobRegistry
    ) async throws -> VaultJobLaunch {
        // Atomic cap-check-and-register: a single actor turn enforces the cap
        // and inserts the job record. Using two separate actor calls
        // (runningJobCount then register) had a TOCTOU window — concurrent
        // launches could all pass the guard before any registered, exceeding
        // the cap. checkAndRegister closes that window.
        let jobID = try await jobRegistry.checkAndRegister(
            kind: .`export`, vaultPath: vaultURL.path, maxJobs: maxConcurrentVaultJobs)

        let bridge = VaultBridge(kit: kit)
        let capturedScope = scope

        Task {
            do {
                // `now: Date()` samples the export instant at the access
                // surface (the deterministic bridge stamps it on the audit
                // receipt). The job result counts this export's stamps;
                // tier-exclusion counts surface via the receipt in the
                // estate diary.
                let capturedJobID = jobID
                let capturedRegistry = jobRegistry
                // A manifest that is unreadable, or newer than this build
                // can merge, fails the job here, before any note is written.
                let manifest = try VaultExportManifest.read(vaultURL: vaultURL)
                try VaultTools.requireMergeableManifest(manifest)
                let exportReport = try await bridge.export(
                    estate: handle, to: vaultURL, scope: capturedScope, now: Date(),
                    progress: { processed, total in
                        Task { await capturedRegistry.updateProgress(
                            jobID: capturedJobID, processed: processed, total: total) }
                    })
                // Stamp ONLY the paths the export wrote (its certification
                // receipt) — never a whole-disk enumeration, which would
                // certify unexported notes and hide their edits from every
                // future reconcile.
                // VaultKit's merge replaces these paths' entries. On a v2
                // manifest it keeps the entries other writers stamped. A
                // legacy manifest (no `version`) is not merged: it is left
                // unchanged and the job reports its `exportedAt` (nothing
                // converts outside `mootx01 upgrade`, ADR 0203).
                let stamps = try VaultTools.exportStamps(
                    vaultURL: vaultURL, writtenPaths: exportReport.notePaths)
                let exportedAt: String
                if let manifest, manifest.version == nil {
                    exportedAt = manifest.exportedAt
                } else {
                    exportedAt = try VaultExportManifest.merge(
                        stamps, stampedAt: Date(), vaultURL: vaultURL).exportedAt
                }
                // Export companion CSVs for dataset handles.
                // Non-fatal — CSV export failures are silently collected so a broken
                // DatasetStore never prevents the vault export from completing.
                // Warnings are not surfaced in the async response.
                _ = await VaultTools.exportDatasetCSVs(
                    vaultURL: vaultURL, kit: kit, handle: handle)
                await jobRegistry.complete(
                    jobID: jobID,
                    result: .exported(ExportResult(
                        noteCount: stamps.count,
                        exportedAt: exportedAt)))
            } catch {
                await jobRegistry.fail(jobID: jobID, tool: "moot_vault_export", cause: error)
            }
        }

        guard let parsedID = UUID(uuidString: jobID) else {
            throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "vault export generated an invalid job id")
        }
        return VaultJobLaunch(
            jobID: parsedID, kind: .export, vaultPath: vaultURL.path,
            noteCount: nil, scope: capturedScope.rawValue)
    }
}

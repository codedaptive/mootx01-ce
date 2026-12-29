// VaultTools+LaunchImport.swift
// The asynchronous vault import launch.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import ServingLib
import VaultKit

extension VaultTools {

    /// Register a vault import job and immediately return its `job_id`.
    ///
    /// The cap (`checkAndRegister`) is acquired BEFORE `hashAllNotes` so
    /// concurrent expensive preflight work is bounded to `maxConcurrentVaultJobs`.
    /// Running `hashAllNotes` outside the cap would let up to the HTTP transport
    /// concurrency limit worth of filesystem traversal + full-file reads +
    /// SHA-256 hashing run simultaneously before the cap was consulted.
    ///
    /// If `hashAllNotes` throws after the slot is acquired (e.g. permission-denied
    /// on a regular `.md` file), `jobRegistry.fail(jobID:)` releases the slot so it
    /// is never permanently consumed. The background `Task`'s own do/catch owns the
    /// slot from the moment the Task is created onward.
    ///
    /// Slot-release invariant: every successful `checkAndRegister` is matched by
    /// exactly one terminal `fail(jobID:)` or `complete(jobID:result:)` on every
    /// code path — the pre-Task catch handles preflight throws; the Task's catch
    /// handles bridge throws.
    ///
    /// The bridge import itself runs in an unstructured `Task`; all captured
/// values satisfy Swift 6 task-capture requirements (see `launchExport` for
    /// the same Sendability analysis). The bridge is idempotent per note's
    /// `stableSourceKey`.

    /// Starts the real asynchronous import and returns its typed lifecycle
    /// receipt.
    static func launchImport(
        kit: GeniusLocusKit, handle: EstateHandle, vaultURL: URL,
        mode: EncodeSpeed, jobRegistry: VaultJobRegistry
    ) async throws -> VaultJobLaunch {
        // Acquire the cap slot BEFORE running the expensive preflight.
        // The cap must bound expensive filesystem/estate work; running hashAllNotes
        // outside checkAndRegister allowed up to the HTTP transport concurrency
        // limit worth of parallel hashing before the cap was consulted.
        // Atomic cap-check-and-register: a single actor turn enforces the cap
        // and inserts the job record, closing the TOCTOU window that existed
        // when count-check and register were two separate actor calls.
        let jobID = try await jobRegistry.checkAndRegister(
            kind: .`import`, vaultPath: vaultURL.path, maxJobs: maxConcurrentVaultJobs)

        // Preflight: enumerate notes while holding the cap slot. Non-regular
        // .md entries (directories, symlinks) are skipped inside hashAllNotes
        // and return 0 without throwing. If this throws on a genuinely
        // unreadable regular .md file, release the slot via fail() so the
        // throwing preflight never permanently consumes a cap slot.
        // Pre-flight: retain the full note map (not just count) so non-dataset paths
        // can be derived below without a second filesystem walk.
        let allNotes: [String: String]
        let noteCount: Int
        do {
            allNotes = try hashAllNotes(vaultURL: vaultURL)
            noteCount = allNotes.count
        } catch {
            // Preflight failed after the slot was acquired — release it so a
            // throwing preflight never permanently consumes a cap slot.
            await jobRegistry.fail(jobID: jobID, tool: "moot_vault_import", cause: error)
            throw error
        }

        // Scan for dataset handle notes (contentKind: 7) before the Task.
        // Scan is synchronous and filesystem-only — no estate access required.
        // The results are Sendable (array of VaultDatasetNoteRecord) and safe to
        // capture in the background Task below.
        //
        // Dataset notes are excluded from the bridge import because DrawerMapping
        // does not re-honour `contentKind` on import — importing them through the
        // standard path creates drawers with contentKind=0 (wrong). They are instead
        // filed through governed `kit.fileDataset` typed GLK filing after the bridge finishes.
        let datasetNotes = VaultTools.scanDatasetNotes(vaultURL: vaultURL)
        let datasetNotePaths = Set(datasetNotes.map { $0.path })
        let nonDatasetPaths: Set<String> = datasetNotes.isEmpty
            ? []
            : Set(allNotes.keys.filter { !datasetNotePaths.contains($0) })

        let bridge = VaultBridge(kit: kit)

        Task {
            do {
                // `now: Date()` samples the import instant at the access
                // surface; the bridge stamps it on the audit receipt.
                let capturedJobID = jobID
                let capturedRegistry = jobRegistry

                // Step A: bridge import for non-dataset notes.
                // When dataset notes are present, use the filtered overload so only
                // non-dataset paths enter the standard capture loop. Otherwise the
                // full (unfiltered) import is used — preserving the progress callback.
                let report: ImportReport
                if datasetNotes.isEmpty {
                    report = try await bridge.importVault(
                        at: vaultURL, into: handle, now: Date(),
                        progress: { processed, total in
                            Task { await capturedRegistry.updateProgress(
                                jobID: capturedJobID, processed: processed, total: total) }
                        },
                        mode: mode)
                } else {
                    // Filtered import: dataset note paths excluded. The filtered
                    // overload has no progress callback (candidate sets are small).
                    report = try await bridge.importVault(
                        at: vaultURL, includingPaths: nonDatasetPaths, into: handle,
                        now: Date(), mode: mode)
                }

                // Step B: import dataset notes through GLK's governed filing path.
                // Non-fatal — dataset import failures do not discard the bridge result.
                _ = await VaultTools.importDatasetNotes(
                    vaultURL: vaultURL,
                    datasetNotes: datasetNotes,
                    kit: kit,
                    handle: handle,
                    now: Date())

                await jobRegistry.complete(
                    jobID: jobID,
                    result: .imported(ImportResult(
                        drawersWritten: report.drawersWritten,
                        drawersUpdated: report.drawersUpdated,
                        itemsSkipped: report.itemsSkipped,
                        tunnelsCreated: report.tunnelsCreated,
                        fdcClassified: report.fdcClassified,
                        fdcUnclassified: report.fdcUnclassified,
                        drawersSkippedUnchanged: report.drawersSkippedUnchanged,
                        drawersSkippedTombstoned: report.drawersSkippedTombstoned)))
            } catch {
                await jobRegistry.fail(jobID: jobID, tool: "moot_vault_import", cause: error)
            }
        }

        guard let parsedID = UUID(uuidString: jobID) else {
            throw JSONRPCError(code: JSONRPCErrorCode.internalError, message: "vault import generated an invalid job id")
        }
        return VaultJobLaunch(
            jobID: parsedID, kind: .import, vaultPath: vaultURL.path,
            noteCount: noteCount, scope: nil)
    }
}

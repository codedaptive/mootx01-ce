import Foundation
import GeniusLocusKit
import LocusKit
import OSLog

// PalaceBridge.importPalace, the bridge's one public entry point.
extension PalaceBridge {

    // MARK: - Public API

    /// Import a MemPalace at `palaceRoot` directly into `handle`, bypassing NoteIR.
    ///
    /// Reads all three palace stores and builds `CaptureFrame`s natively.
    /// Returns an `ImportReport` with counts of committed writes, updates, skips,
    /// and tunnels created. Typed capture refusals are counted as skips without
    /// aborting the import; other errors propagate. A KG entity or triple whose id
    /// is empty or NULL is counted in `itemsSkipped` and nothing is written for it.
    /// A receipt diary entry is filed under `VaultBridge.receiptAgentName`.
    ///
    /// Each `EstateImportExclusion` hold, keyed by `handle.estateUUID`, admits one import into
    /// the estate at a time. This import takes two holds, so another import can run between
    /// them: the write window (`importPalaceWindow`, dedup snapshot through the last capture,
    /// tunnel and KG write, with its progress callbacks), then the receipt. Palace files are
    /// read before the first hold; the encode enqueue runs between the holds; the deferred
    /// reindex, whose fact pass runs detached, and the last progress tick run after both. A
    /// `progress` callback under a hold must not start an import into this estate and wait on it.
    ///
    /// - Parameters:
    ///   - palaceRoot: Filesystem URL for the palace root directory (the folder
    ///     that contains the `palace/` subdirectory holding `chroma.sqlite3`).
    ///   - handle: The estate to import into.
    ///   - now: Caller-supplied timestamp (determinism — never call `Date()` inside).
    ///   - mode: The encode SPEED (drain QoS) for the import's background
    ///     encoding: `.foreground` (default) drains hard on the performance
    ///     cores; `.background` yields for very large imports. SPEED only — the
    ///     WRITE strategy is fixed (not caller-chosen): chroma rows use `captureBatch`
    ///     in `ImportPolicy.bulkWindow`-sized transaction windows, so no transaction
    ///     holds the write lock across an arbitrarily large source. A typed refusal
    ///     re-runs that window as batches of one; KG entities, triples and tunnels
    ///     are captured individually.
    /// - Throws: `CancellationError` when the task is cancelled while it waits for another
    ///   import into the same estate, before anything is written.
    public func importPalace(
        at palaceRoot: URL,
        into handle: EstateHandle,
        now: Date,
        progress: VaultProgress? = nil,
        mode: EncodeSpeed = .foreground
    ) async throws -> ImportReport {
        // Pre-read tunnels.json so their source wings are available before the
        // existingTunnelSignatures snapshot. Without this, a re-import would not
        // find tunnels created by a prior import (their sourceWing comes from
        // the JSON, not from the drawer wing set).
        //
        // The palace root is UNTRUSTED input (see the trust-posture note
        // at the top of MemPalaceImportLimits.swift). One budget covers this
        // whole import — the tunnels.json size check below and every
        // SQLite read further down — so the row and byte ceilings are
        // totals for the import rather than a fresh allowance per store.
        let budget = MemPalaceImportBudget(limits: limits)
        let tunnelsURL = palaceRoot
            .appendingPathComponent(MemPalaceChromaAdapter.tunnelsRelativePath)
        var preloadedTunnelRecords: [MemPalaceChromaAdapter.TunnelRecord] = []
        if FileManager.default.fileExists(atPath: tunnelsURL.path) {
            // Charged from the filesystem size BEFORE the file is opened,
            // so an oversized tunnels.json is never read into memory.
            try budget.chargeTunnelsFile(
                byteCount: MemPalaceChromaAdapter.fileByteCount(at: tunnelsURL),
                path: tunnelsURL.path)
            let data = try Data(contentsOf: tunnelsURL)
            do {
                preloadedTunnelRecords = try JSONDecoder().decode(
                    [MemPalaceChromaAdapter.TunnelRecord].self, from: data
                )
            } catch {
                throw VaultKitError.adapterError(
                    "tunnels.json is malformed at \(tunnelsURL.path): \(error)")
            }
        }

        var chromaRows: [(embeddingID: String, metadata: [String: String], isCloset: Bool)] = []
        let chromaPath = palaceRoot
            .appendingPathComponent(MemPalaceChromaAdapter.chromaRelativePath).path
        if FileManager.default.fileExists(atPath: chromaPath) {
            let db = try SQLiteReadOnly(path: chromaPath, budget: budget)
            for (collection, isCloset) in [
                (Self.drawersCollection, false), (Self.closetsCollection, true)
            ] {
                guard let segmentID = try MemPalaceChromaAdapter.metadataSegmentID(
                    db: db, collection: collection
                ) else { continue }
                for (embeddingID, metadata) in try MemPalaceChromaAdapter.metadataRows(
                    db: db, segmentID: segmentID
                ) {
                    chromaRows.append((embeddingID, metadata, isCloset))
                }
            }
        }

        let (report, processed, liveDrawerIDs) = try await EstateImportExclusion.shared.withExclusion(
            handle.estateUUID
        ) {
            try await importPalaceWindow(
                palaceRoot: palaceRoot,
                into: handle,
                chromaRows: chromaRows,
                tunnelRecords: preloadedTunnelRecords,
                budget: budget,
                now: now,
                progress: progress,
                mode: mode
            )
        }

        var tailReport = report
        let importedDrawerIDs = Set(liveDrawerIDs)
        tailReport.enqueuedForEncode = try await kit.enqueueMissingDrawers(
            handle: handle, among: importedDrawerIDs, now: now).enqueued
        if tailReport.enqueuedForEncode > 0 {
            await kit.requestRetrainIfResident(handle, now: now)
        }

        let receiptReport = tailReport
        try await EstateImportExclusion.shared.withExclusionIgnoringCancellation(handle.estateUUID) {
            try await writeImportReceipt(receiptReport, source: palaceRoot.path, handle: handle, now: now)
        }
        do {
            _ = try await kit.reindexMissingDeferred(handle: handle, now: now, among: importedDrawerIDs)
        } catch {
            log.error("palace-bridge import: deferred reindex failed: \(error, privacy: .public)")
        }
        log.info(
            """
            palace-bridge import: \(receiptReport.drawersWritten, privacy: .public) written, \
            \(receiptReport.drawersUpdated, privacy: .public) updated, \
            \(receiptReport.itemsSkipped, privacy: .public) skipped, \
            \(receiptReport.drawersSkippedUnchanged, privacy: .public) unchanged, \
            \(receiptReport.drawersSkippedTombstoned, privacy: .public) tombstoned, \
            \(receiptReport.tunnelsCreated, privacy: .public) tunnels
            """
        )
        if processed > 0 { progress?(processed, chromaRows.count) }
        return receiptReport
    }
}

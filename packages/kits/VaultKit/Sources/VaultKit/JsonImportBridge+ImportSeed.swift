// JsonImportBridge.importSeed: parse, the held write window, encode enqueue, receipt.

import Foundation
import OSLog
import LocusKit
import GeniusLocusKit

// MARK: - Import pipeline (phases 1–8)

extension JsonImportBridge {

    /// Import a seed file (schema v1) into the estate.
    ///
    /// Phases: (1) parse under the byte ceiling, (2) total validation —
    /// any violation is ZERO writes and one error naming the first
    /// offending element, (3) one occupied-lineage lookup + resume check:
    /// a record the estate already holds exactly as the seed says is skipped,
    /// a record whose lineage is present with anything different is a hard
    /// error before any write, (4) pure frame build in file order, (5)
    /// windowed bulk write of the records not yet present via `captureBatch`
    /// in `ImportPolicy.bulkWindow` transaction windows, (6) intra-file
    /// relationship pass (facts, tunnels not already present).
    ///
    /// Resumable: re-sending a seed whose earlier import stopped part way
    /// (crash, kill, reboot) writes only what is missing, so the estate ends
    /// holding every record once. Into an empty estate nothing is present and
    /// the import is exactly the fresh import.
    ///
    /// Waits while another import into the same estate holds its import exclusion. This import
    /// holds it twice, for the write window (resume check through relationship pass) and for
    /// the receipt; parsing, and the encode enqueue between the two holds, run without it.
    ///
    /// Determinism: `now` is caller-supplied and stamps drawer filing times
    /// unless a record supplies `capture_date`, plus tunnel and fact filing
    /// times, encode enqueue times and the receipt. Drawer event times come
    /// from the records. The same seed file and `now` into a fresh estate
    /// produce the same inventory across runs and ports.
    ///
    /// - Parameters:
    ///   - seedURL: the seed JSON file on the local filesystem.
    ///   - defaultWing: wing for records that omit `wing`; nil uses the
    ///     estate default wing.
    ///   - progress: called with `(processed, total)` every 10 records and once at the end.
    ///     The windowed calls run while this import holds the estate's import exclusion, so
    ///     the callback must not start an import into the same estate and wait for it.
    ///   - mode: encode SPEED for the deferred encode work (foreground
    ///     drains hard; background yields). SPEED only: the write
    ///     strategy is always windowed bulk (`ImportPolicy.bulkWindow`).
    /// - Throws: `GeniusLocusKitError.estateNotOpen` when the estate is
    ///   closed, or closes, before the import finishes; `CancellationError` only when the
    ///   task is cancelled while it waits for the write-window hold, before anything is
    ///   written (the receipt hold does not throw it).
    public func importSeed(
        at seedURL: URL,
        into handle: EstateHandle,
        defaultWing: String? = nil,
        now: Date,
        progress: VaultProgress? = nil,
        mode: EncodeSpeed = .foreground
    ) async throws -> JsonImportReport {
        // No hold here: the internal form takes the exclusion, which is not reentrant.
        try await importSeed(
            at: seedURL, into: handle, defaultWing: defaultWing, now: now,
            progress: progress, mode: mode, windowSize: ImportPolicy.bulkWindow)
    }

    /// Internal seam with an explicit `windowSize` so the windowed-write
    /// bookkeeping is testable without a fixture of several windows. Production
    /// entry (above) always passes `ImportPolicy.bulkWindow`.
    ///
    /// Takes `EstateImportExclusion` for `handle.estateUUID` twice: around
    /// `importSeedWindow` (phases 3–6) and around the receipt. Parsing, the encode
    /// enqueue and the final progress tick run without it. The caller must not hold it.
    func importSeed(
        at seedURL: URL,
        into handle: EstateHandle,
        defaultWing: String?,
        now: Date,
        progress: VaultProgress?,
        mode: EncodeSpeed,
        windowSize: Int
    ) async throws -> JsonImportReport {
        // Phase 1 — byte ceiling charged from the on-disk size BEFORE the
        // file is read (palace pattern), then parse + total validation
        // (phase 2). Zero estate interaction until both pass.
        guard FileManager.default.fileExists(atPath: seedURL.path) else {
            throw VaultKitError.adapterError("seed file not found at \(seedURL.path)")
        }
        let onDiskBytes = MemPalaceChromaAdapter.fileByteCount(at: seedURL)
        guard onDiskBytes <= limits.maxSeedFileBytes else {
            throw VaultKitError.adapterError(
                "seed file exceeds byte ceiling: \(onDiskBytes) bytes > limit \(limits.maxSeedFileBytes) at \(seedURL.path)")
        }
        let data = try Data(contentsOf: seedURL)
        let file = try JsonSeedFile.parse(data: data, limits: limits, now: now)

        // Phases 3–6 under one hold that starts before the resume check: a record another
        // import landed between that check and these writes would be written twice (I-19).
        let window = try await EstateImportExclusion.shared.withExclusion(handle.estateUUID) {
            try await importSeedWindow(
                file: file, into: handle, defaultWing: defaultWing, now: now,
                progress: progress, mode: mode, windowSize: windowSize)
        }
        var report = window.report

        // Phase 7 — deferred encode backfill. The import returns when its
        // rows are durable; `reindexMissingDeferred` counts the missing set
        // for the report and runs the auto-continued backfill (passes,
        // retrain tail, Merkle rollup) on a detached task — the
        // `moot_palace_import` background contract. Callers watch
        // `moot_drain_status` / `moot_rebuild_status` converge; the
        // importer adds no drain barrier of its own and never dreams —
        // those are caller protocol steps in the seed-run protocol.
        //
        // The sweep covers only THIS call's drawers (`report.drawerIDByRecordID`:
        // written now plus already present), so an import into an estate that
        // other calls also fill queues its own unindexed drawers and no one
        // else's. A resumed import still queues its present-but-unindexed
        // drawers; present and already indexed ones are skipped by the sweep.
        //
        // No hold here (B-6): the pending-count sweep is encode work, not an import write, and
        // holding the exclusion across it would hold up every other import into the estate.
        report.enqueuedForEncode = try await kit.reindexMissingDeferred(
            handle: handle, now: now, among: Set(report.drawerIDByRecordID.values))
        if report.enqueuedForEncode > 0 {
            await kit.requestRetrainIfResident(handle, now: now)
        }

        // Phase 8 — audit receipt in the established receipt shape plus `seedSha256` over the
        // exact input bytes, so any estate is traceable to the seed file that built it.
        report.seedSha256 = Self.sha256Hex(data)
        // The receipt is an estate write, so it runs under a short hold of its own, as the
        // Rust receipt lock does (I-19). The writes above have landed, so a task cancelled
        // while it queues for this hold must still file their receipt.
        try await EstateImportExclusion.shared.withExclusionIgnoringCancellation(handle.estateUUID) {
            try await writeImportReceipt(report, source: seedURL.path, handle: handle, now: now)
        }

        log.info(
            """
            json-import: \(report.drawersWritten, privacy: .public) drawers \
            (\(report.drawersAlreadyPresent, privacy: .public) already present), \
            \(report.factsWritten, privacy: .public) facts, \
            \(report.tunnelsCreated, privacy: .public) tunnels, \
            \(report.enqueuedForEncode, privacy: .public) enqueued for encode \
            from seed \(file.name, privacy: .public)
            """
        )
        // Final 100% tick so the caller sees completion at the true total.
        if window.processed > 0 { progress?(window.processed, file.records.count) }
        return report
    }
}

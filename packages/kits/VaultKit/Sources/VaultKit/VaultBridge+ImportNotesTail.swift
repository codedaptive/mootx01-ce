import Foundation
import OSLog
import GeniusLocusKit

// VaultBridge.importNotesTail, the import core's tail: encode enqueue, retrain request, receipt.
extension VaultBridge {

    /// Finishes an import whose capture window has returned `report`: enqueues the estate's
    /// unencoded drawers for encode (`tail` picks whether the reply waits for the drain),
    /// requests a retrain when the estate is resident and the import queued a drawer for encode,
    /// writes the audit receipt, and returns
    /// the report with `enqueuedForEncode` set.
    ///
    /// The caller must NOT hold `EstateImportExclusion` for `handle.estateUUID`: this function
    /// takes it only around the receipt.
    func importNotesTail(
        _ report: ImportReport,
        into handle: EstateHandle,
        source: String,
        now: Date,
        tail: ImportTail
    ) async throws -> ImportReport {
        var report = report
        // No hold here: `reindexMissing` waits for the encode drain (B-6), so holding the
        // exclusion would stall every other import into the estate for the whole encode.
        switch tail {
        case .inReply:
            report.enqueuedForEncode = try await kit.reindexMissing(handle: handle, now: now, retrainTail: false)
        case .enqueueOnly:
            report.enqueuedForEncode = try await kit.enqueueMissingDrawers(handle: handle, among: nil, now: now).enqueued
        }
        if report.enqueuedForEncode > 0 {
            await kit.requestRetrainIfResident(handle, now: now)
        }

        // The receipt is an estate write, so it runs under a short hold of its own, as the
        // Rust tail lock does (I-19). The captures have already landed, so a cancelled task
        // still waits its turn and writes the receipt.
        try await EstateImportExclusion.shared.withExclusionIgnoringCancellation(handle.estateUUID) {
            try await writeImportReceipt(report, source: source, handle: handle, now: now)
        }
        Self.log.info(
            "imported vault: \(report.drawersWritten, privacy: .public) written, \(report.drawersUpdated, privacy: .public) updated, \(report.itemsSkipped, privacy: .public) skipped, \(report.drawersSkippedUnchanged, privacy: .public) unchanged, \(report.drawersSkippedTombstoned, privacy: .public) tombstoned, \(report.drawersSkippedPartialWrite, privacy: .public) refused-update (typed capture refusal, rolled back), \(report.enqueuedForEncode, privacy: .public) enqueued for encode"
        )
        return report
    }
}

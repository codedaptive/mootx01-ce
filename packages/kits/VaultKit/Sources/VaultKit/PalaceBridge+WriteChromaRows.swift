import Foundation
import GeniusLocusKit
import LocusKit

// PalaceBridge.writeChromaRows, the guarded, windowed captureBatch of a palace's chroma rows.
extension PalaceBridge {

    /// Builds a guarded `CaptureFrame` for each chroma row and captures the qualified frames
    /// with `captureBatch` in `ImportPolicy.bulkWindow`-sized windows. A typed refusal re-runs
    /// its window as batches of one; other errors propagate. Adds the guard skips, committed
    /// writes and refusals to `report`, counts committed rows in `processed`, fires
    /// `progress(processed, chromaRows.count)` every 10 committed rows, and appends to
    /// `liveDrawerIDs` the id of every captured row and of every unchanged row present in
    /// `existingDrawerIDByLineage`.
    ///
    /// The caller holds `EstateImportExclusion` for `handle.estateUUID`, and the snapshots
    /// were taken under that same hold; this function takes no lock, because the exclusion
    /// is not reentrant.
    func writeChromaRows(
        _ chromaRows: [(embeddingID: String, metadata: [String: String], isCloset: Bool)],
        into handle: EstateHandle,
        existingLineageIDs: Set<UUID>,
        existingSensitivityByLineage: [UUID: AdjectiveSensitivity],
        tombstonedLineageIDs: Set<UUID>,
        existingContentByLineage: [UUID: String],
        existingExportabilityByLineage: [UUID: AdjectiveExportability],
        existingDrawerIDByLineage: [UUID: String],
        now: Date,
        progress: VaultProgress?,
        report: inout ImportReport,
        processed: inout Int,
        liveDrawerIDs: inout [String]
    ) async throws {
        // Passed to the progress callback so it reports `processed/total` (not `/0`); fired
        // every 10 records for live feedback on long imports. The callback runs while the
        // estate's import exclusion is held, so it must not start an import into the same
        // estate and wait for it: that import would wait on this one, which waits on it.
        let total = chromaRows.count

        var batchFrames: [(frame: CaptureFrame, isUpdate: Bool)] = []
        for row in chromaRows {
            if let (frame, isUpdate) = buildChromaFrame(
                embeddingID: row.embeddingID,
                metadata: row.metadata,
                isCloset: row.isCloset,
                existingLineageIDs: existingLineageIDs,
                existingSensitivityByLineage: existingSensitivityByLineage,
                tombstonedLineageIDs: tombstonedLineageIDs,
                existingContentByLineage: existingContentByLineage,
                existingExportabilityByLineage: existingExportabilityByLineage,
                existingDrawerIDByLineage: existingDrawerIDByLineage,
                presentDrawerIDs: &liveDrawerIDs,
                now: now,
                report: &report
            ) {
                batchFrames.append((frame, isUpdate))
            }
        }
        // Bound each transaction by bulkWindow so no write lock or classified
        // in-memory batch spans an arbitrarily large source. There is no size gate.
        var start = 0
        while start < batchFrames.count {
            let end = min(start + ImportPolicy.bulkWindow, batchFrames.count)
            let window = Array(batchFrames[start..<end])
            do {
                liveDrawerIDs += try await kit.captureBatch(handle, window.map(\.frame), now: now).map(\.id)
                for item in window {
                    if item.isUpdate { report.drawersUpdated += 1 } else { report.drawersWritten += 1 }
                    report.fdcUnclassified += 1
                    processed += 1
                    if processed % 10 == 0 { progress?(processed, total) }
                }
            } catch {
                guard DrawerMapping.disciplineViolationReason(error) != nil else { throw error }
                for item in window {
                    do {
                        liveDrawerIDs += try await kit.captureBatch(handle, [item.frame], now: now).map(\.id)
                    } catch {
                        guard DrawerMapping.disciplineViolationReason(error) != nil else { throw error }
                        if item.isUpdate {
                            report.drawersSkippedPartialWrite += 1
                        } else {
                            report.itemsSkipped += 1
                        }
                        continue
                    }
                    if item.isUpdate { report.drawersUpdated += 1 } else { report.drawersWritten += 1 }
                    report.fdcUnclassified += 1
                    processed += 1
                    if processed % 10 == 0 { progress?(processed, total) }
                }
            }
            start = end
        }
    }
}

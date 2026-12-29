import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.importNotesIndividually, the per-item import for the size gate and refused bulk batches.
extension VaultBridge {

    /// Import notes per item for the size gate or a refused bulk batch, sharing
    /// the same snapshot and outcome accounting in both paths.
    func importNotesIndividually(
        _ notes: [NoteIR],
        into handle: EstateHandle,
        drawerState: DrawerState,
        existingSensitivityByLineage: [UUID: AdjectiveSensitivity],
        tombstonedLineageIDs: Set<UUID>,
        existingTunnelSignatures: inout Set<[UInt8]>,
        report: inout ImportReport,
        now: Date
    ) async throws {
        for note in notes {
            let outcome = try await mapping.importNote(
                note,
                kit: kit,
                handle: handle,
                existingLineageIDs: drawerState.lineageIDs,
                existingSensitivityByLineage: existingSensitivityByLineage,
                tombstonedLineageIDs: tombstonedLineageIDs,
                existingContentByLineage: drawerState.contentByLineage,
                existingStableSourceKeyByLineage: drawerState.stableSourceKeyByLineage,
                existingTunnelSignatures: &existingTunnelSignatures,
                now: now
            )
            switch outcome {
            case let .written(tunnels, classified):
                report.drawersWritten += 1
                report.tunnelsCreated += tunnels
                if classified { report.fdcClassified += 1 } else { report.fdcUnclassified += 1 }
                recordDroppedFields(of: note, in: &report)
            case let .updated(tunnels, classified):
                report.drawersUpdated += 1
                report.tunnelsCreated += tunnels
                if classified { report.fdcClassified += 1 } else { report.fdcUnclassified += 1 }
                recordDroppedFields(of: note, in: &report)
            case .skipped:
                report.itemsSkipped += 1
            case .skippedUnchanged:
                // Content-idempotent no-op: lineage active, content unchanged.
                // No substrate write occurs; the count is surfaced for observability.
                report.drawersSkippedUnchanged += 1
            case .skippedTombstoned:
                // Tombstone respected: lineage was erased, not resurrected.
                // Surfaced in the report so callers know which notes were blocked.
                report.drawersSkippedTombstoned += 1
            case .skippedWithPartialWrite:
                // The typed refusal rolled back this update's cascade, leaving
                // the estate unchanged. Count it separately from itemsSkipped
                // for both size-gated imports and refused-batch re-runs.
                report.drawersSkippedPartialWrite += 1
            }
        }
    }
}

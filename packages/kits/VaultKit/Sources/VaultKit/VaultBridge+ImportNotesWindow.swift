import Foundation
import GeniusLocusKit
import LocusKit

// VaultBridge.importNotesWindow, the import core's exclusive window: snapshot through the last tunnel write.
extension VaultBridge {

    /// Captures canonical notes into an estate: the existing-state snapshots, the size-gated
    /// write (one bulk `captureBatch`, or per item through `importNotesIndividually`), and the
    /// KG/tunnel post-capture work. A typed `VerbError.disciplineViolation` rolls back the batch
    /// and re-runs only the qualified notes per item; other batch errors throw. A note of kind
    /// `kg_entity` or `kg_triple` with an empty `stableSourceKey` is counted in `itemsSkipped`
    /// and nothing is written for it.
    ///
    /// The caller holds `EstateImportExclusion` for `handle.estateUUID`; this function takes no
    /// lock itself, because the exclusion is not reentrant and `importVaultReconciling` must
    /// hold it from its own selection snapshot onward.
    ///
    /// - Parameter precomputedDrawerState: a snapshot the caller already took under the same
    ///   hold, used instead of a second full-hydration scan of every drawer; nil takes one here.
    func importNotesWindow(
        _ notes: [NoteIR],
        into handle: EstateHandle,
        now: Date,
        mode: EncodeSpeed,
        precomputedDrawerState: DrawerState?
    ) async throws -> ImportReport {
        // Declare the encode SPEED for this import's background drain before any
        // encode work is enqueued. SPEED only; the write strategy is size-gated below.
        await kit.setEncodeSpeed(mode, for: handle)
        // Snapshot existing state once so written-vs-updated and tunnel
        // de-duplication need no per-note probe.
        // existingContentByLineage: the verbatim content of every active
        // drawer keyed by lineageID, used by the content-idempotent check to
        // skip re-imports where nothing changed.
        let drawerState: DrawerState
        if let precomputedDrawerState {
            drawerState = precomputedDrawerState
        } else {
            drawerState = try await existingDrawerState(handle: handle, now: now)
        }
        let (existingLineageIDs, existingWings, existingContentByLineage, existingStableSourceKeyByLineage) =
            drawerState
        // The current tier of every believed drawer across ALL sensitivity
        // levels, so the import sensitivity floor can never be lowered by a
        // re-import (supersession-downgrade defense — see importNote).
        let existingSensitivityByLineage = try await existingSensitivityByLineage(handle: handle, now: now)
        // tombstonedLineageIDs: lineage IDs that exist in the estate but
        // whose last known state is erased or withdrawn. A note whose lineage
        // is in this set must NOT be resurrected on re-import.
        let tombstonedLineageIDs = try await existingTombstonedLineageIDs(
            handle: handle, now: now, activeLineageIDs: existingLineageIDs)
        var existingTunnelSignatures = try await existingTunnelSignatures(
            handle: handle, wings: existingWings
        )

        var report = ImportReport()
        // A KG entity or triple whose id was empty or NULL has no identity to
        // key a lineage on, whichever adapter produced it; every such note
        // would share the "" lineage. Notes of other kinds are untouched.
        let keyed = notes.filter {
            !(($0.kind == "kg_entity" || $0.kind == "kg_triple") && $0.stableSourceKey.isEmpty)
        }
        report.itemsSkipped = notes.count - keyed.count

        // Size gate (automatic — NOT user-controlled), single-sourced in
        // ImportPolicy; only this NoteIR path consults it. PalaceBridge and
        // JsonImportBridge always write in bulkWindow windows. A source at
        // or below the threshold is written in one bulk `captureBatch`
        // transaction; a larger one streams per-item so no single transaction
        // holds the write lock across hundreds of thousands of notes.
        guard ImportPolicy.useBulk(itemCount: keyed.count) else {
            try await importNotesIndividually(
                keyed,
                into: handle,
                drawerState: drawerState,
                existingSensitivityByLineage: existingSensitivityByLineage,
                tombstonedLineageIDs: tombstonedLineageIDs,
                existingTunnelSignatures: &existingTunnelSignatures,
                report: &report,
                now: now
            )
            return report
        }
        // Bulk path: collect qualified (note, frame, isUpdate, classified)
        // tuples, submit all frames in one transaction, then apply post-capture
        // work (KG facts, tunnels) per-note using the returned drawer IDs.
        // Guard-skipped notes update report counters inside buildNoteFrame.
        var qualified: [(note: NoteIR, frame: CaptureFrame, isUpdate: Bool, classified: Bool)] = []
        for note in keyed {
            if let (frame, isUpdate, classified) = mapping.buildNoteFrame(
                for: note,
                existingLineageIDs: existingLineageIDs,
                existingSensitivityByLineage: existingSensitivityByLineage,
                tombstonedLineageIDs: tombstonedLineageIDs,
                existingContentByLineage: existingContentByLineage,
                existingStableSourceKeyByLineage: existingStableSourceKeyByLineage,
                report: &report
            ) {
                qualified.append((note, frame, isUpdate, classified))
            }
        }
        guard !qualified.isEmpty else { return report }
        let drawers: [Drawer]
        do {
            drawers = try await kit.captureBatch(handle, qualified.map(\.frame), now: now)
        } catch {
            guard DrawerMapping.disciplineViolationReason(error) != nil else { throw error }
            // A typed refusal rolls back the entire batch. Re-run only
            // qualified notes against the same snapshot: buildNoteFrame
            // already counted empty, unchanged and tombstoned skips.
            // Per-item capture isolates each refusal so accepted notes,
            // the encode sweep and the receipt can still complete.
            try await importNotesIndividually(
                qualified.map(\.note),
                into: handle,
                drawerState: drawerState,
                existingSensitivityByLineage: existingSensitivityByLineage,
                tombstonedLineageIDs: tombstonedLineageIDs,
                existingTunnelSignatures: &existingTunnelSignatures,
                report: &report,
                now: now
            )
            return report
        }
        for (item, drawer) in zip(qualified, drawers) {
            let tunnels = try await mapping.applyNotePostCapture(
                note: item.note,
                frame: item.frame,
                drawer: drawer,
                kit: kit,
                handle: handle,
                existingTunnelSignatures: &existingTunnelSignatures,
                now: now
            )
            if item.isUpdate {
                report.drawersUpdated += 1
            } else {
                report.drawersWritten += 1
            }
            report.tunnelsCreated += tunnels
            if item.classified { report.fdcClassified += 1 } else { report.fdcUnclassified += 1 }
            recordDroppedFields(of: item.note, in: &report)
        }
        return report
    }
}

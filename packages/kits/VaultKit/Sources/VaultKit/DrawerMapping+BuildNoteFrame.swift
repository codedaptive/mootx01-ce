import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.buildNoteFrame, the guarded CaptureFrame for one note of a bulk import.
extension DrawerMapping {

    // MARK: - Batch helpers

    /// Apply import guards and build a `CaptureFrame` for `note` without
    /// calling `kit.capture`. Returns `nil` (with `report` counters updated
    /// for the skip) when any guard fires. The caller is responsible for
    /// incrementing `drawersWritten`/`drawersUpdated` on a non-nil return.
    ///
    /// Used by `importNotes`' bulk path (when the size gate selects one
    /// transaction): frames are collected first, then submitted in a single
    /// `captureBatch` call; post-capture work (KG
    /// facts, tunnels) runs afterward via `applyNotePostCapture`.
    func buildNoteFrame(
        for note: NoteIR,
        existingLineageIDs: Set<UUID>,
        existingSensitivityByLineage: [UUID: AdjectiveSensitivity],
        tombstonedLineageIDs: Set<UUID>,
        existingContentByLineage: [UUID: String],
        existingStableSourceKeyByLineage: [UUID: String],
        report: inout ImportReport
    ) -> (frame: CaptureFrame, isUpdate: Bool, classified: Bool)? {
        let content = note.flattenedBody
        guard !content.isEmpty else {
            report.itemsSkipped += 1
            return nil
        }
        var (frame, classified) = makeCaptureFrame(for: note, content: content)

        // Security: moot_id lineage-hijack guard. A crafted `moot_id` in
        // imported frontmatter can claim an existing in-estate lineage, causing
        // an imported note to overwrite another note's content.
        //
        // WHAT THIS DEFENDS: a note arriving at a path OTHER than the claimed
        // lineage's expected export path, with changed content, is refiled
        // under its own FNV lineage; the claimed drawer is untouched.
        //
        // WHAT IT DOES NOT DEFEND: a note at the claimed lineage's OWN expected
        // export path is accepted as an update regardless of content. That case
        // is indistinguishable from the legitimate round-trip this feature
        // exists to support (export → edit in Obsidian → re-import): both
        // produce the identical artifact — a changed file at the exported path
        // carrying the exported moot_id. Same-path spoofing is therefore NOT
        // covered, and no discriminator over the file can cover it without
        // breaking the round-trip. Both halves of this boundary are pinned by
        // tests: `samepathHostileContentIsIndistinguishableFromLegitimateEdit`
        // and `mootIDHijackGuardBlocksBodyReplacement`.
        //
        // The recorded key compared below is RECOMPUTED from current estate
        // wing/room/slug on every import (see VaultBridge.existingDrawerState).
        // It is not persisted or authenticated provenance. The vault tree is
        // attacker-controlled input, and nothing inside it — including
        // `.moot/export-manifest.json` — is an authentication anchor: whoever
        // can plant a note can plant a manifest.
        //
        // The guard fires when ALL THREE conditions hold:
        //   1. The claimed UUID is already in the estate (it targets an existing
        //      lineage rather than introducing a new one), AND
        //   2. The note's vault path does NOT match the export path recorded for
        //      the claimed lineage (path-identity discriminator). Fallback when
        //      no export path is recorded: the claimed UUID does not match
        //      FNV(stableSourceKey) — retained only for drawers whose export
        //      path is unknown (e.g. first-time import), AND
        //   3. The incoming CONTENT differs from what the estate has for that
        //      lineage (a content-replacement is being attempted).
        //
        // Condition 3 permits sensitivity-only upgrades on unchanged content —
        // the common and legitimate case where an export/re-import cycle needs
        // to raise a drawer's tier without altering its body.
        let fnvLineage = Self.lineageID(forStableSourceKey: note.stableSourceKey)
        if let claimedID = frame.lineageID,
           existingLineageIDs.contains(claimedID),
           existingContentByLineage[claimedID] != content {
            // Determine whether the note's vault path is foreign to the claimed
            // lineage. Primary check: path-identity. Fallback: FNV check when
            // no export path is recorded for this lineage.
            let isPathForeign: Bool
            if let recordedKey = existingStableSourceKeyByLineage[claimedID] {
                isPathForeign = recordedKey != note.stableSourceKey
            } else {
                isPathForeign = claimedID != fnvLineage
            }
            if isPathForeign {
                // Foreign path claiming an existing lineage with different body —
                // reject the moot_id claim and file under the note's own FNV lineage.
                frame.lineageID = fnvLineage
            }
        }

        let lineage = frame.lineageID ?? fnvLineage
        if tombstonedLineageIDs.contains(lineage) {
            report.drawersSkippedTombstoned += 1
            return nil
        }
        let isUpdate = existingLineageIDs.contains(lineage)
        let requestedSensitivity = frame.sensitivity
        let existingTier = existingSensitivityByLineage[lineage]
        let isSensitivityUpgrade = existingTier.map { requestedSensitivity.rawValue > $0.rawValue } ?? false
        if isUpdate, let existingContent = existingContentByLineage[lineage],
           existingContent == content, !isSensitivityUpgrade {
            report.drawersSkippedUnchanged += 1
            return nil
        }
        if let existingTier = existingSensitivityByLineage[lineage],
           existingTier.rawValue > frame.sensitivity.rawValue {
            frame.sensitivity = existingTier
        }
        return (frame, isUpdate, classified)
    }
}

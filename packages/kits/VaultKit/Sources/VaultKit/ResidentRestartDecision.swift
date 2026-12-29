import Foundation
import LocusKit

/// What the resident startup import does with an exported note it holds no
/// baseline for (S-35, S-36).
///
/// A manifest stamp is only compared: its row id against the id of the row the
/// estate believes for the note's lineage, its hash against the hash of the file
/// as just read. It never selects, writes or supersedes a row (S-545 item 6).
enum ResidentRestartDecision: Sendable, Equatable {
    /// Both sides changed: the estate version is kept and one conflict is recorded.
    case conflict
    /// Only the vault changed, or S-35 imports the note: import it.
    case importNote
    /// Only the estate changed: skip the import; the export writes the estate version.
    case awaitExport
    /// Neither side changed: nothing to do.
    case unchanged
    /// No usable stamp and the body matches no row of the lineage: import it and
    /// record it with `BlockedVaultImportReason.importedWithoutStamp` (S-545).
    case importWithoutStamp

    /// Decide from the note's stamp, when there is a usable one, else from S-35's row rules.
    ///
    /// A stamp is usable when the manifest is at version 2, the path has an entry,
    /// the entry names a row and the lineage has a believed row. With one, the vault
    /// changed when `vaultText`'s SHA-256 differs from the stamp's, and the estate
    /// changed when the believed row is not the stamped row. Without one, an S-35
    /// superseded-row match awaits export, a body matching no row of a lineage that
    /// has rows imports with a record, and anything else imports.
    static func decide(
        stamp: VaultExportManifestEntry?, manifestVersion: Int?, vaultText: String,
        believedRowID: String?, s35: VaultResidentService.StartupClassification, bodyMatchesNoRow: Bool
    ) -> ResidentRestartDecision {
        guard manifestVersion == VaultExportManifest.schemaVersion, let stamp,
              let stampedRowID = stamp.drawerID, let believedRowID else {
            if s35 == .awaitExport { return .awaitExport }
            return bodyMatchesNoRow ? .importWithoutStamp : .importNote
        }
        let vaultChanged = VaultExportManifestEntry.sha256Hex(of: vaultText) != stamp.sha256
        let estateChanged = !sameRow(believedRowID, stampedRowID)
        switch (vaultChanged, estateChanged) {
        case (true, true): return .conflict
        case (true, false): return .importNote
        case (false, true): return .awaitExport
        case (false, false): return .unchanged
        }
    }

    /// Decide for a startup note whose path stamp may be in `manifest`, against the
    /// non-tombstoned rows of `lineage` in `drawers`.
    static func decide(
        for note: NoteIR, lineage: UUID, vaultText: String,
        manifest: VaultExportManifest?, drawers: [Drawer]
    ) -> ResidentRestartDecision {
        let rows = drawers.filter {
            $0.lineageID == lineage && $0.tombstonedAt == nil && $0.state != .tombstoned
        }
        let body = note.flattenedBody
        return decide(
            stamp: manifest?.files[note.stableSourceKey + ".md"], manifestVersion: manifest?.version,
            vaultText: vaultText, believedRowID: believedRow(of: lineage, in: drawers)?.id,
            s35: VaultResidentService.startupClassification(for: note, lineage: lineage, in: drawers),
            bodyMatchesNoRow: !rows.isEmpty && !rows.contains { $0.content == body }
        )
    }

    /// The believed, non-tombstoned row of `lineage` among `drawers`, if there is one.
    static func believedRow(of lineage: UUID, in drawers: [Drawer]) -> Drawer? {
        drawers.first {
            $0.lineageID == lineage && $0.isCurrentlyBelieved && $0.tombstonedAt == nil && $0.state != .tombstoned
        }
    }

    /// Row ids are the same row when both parse as UUIDs and are equal, so case
    /// does not matter; otherwise the strings must be equal.
    private static func sameRow(_ lhs: String, _ rhs: String) -> Bool {
        if let left = UUID(uuidString: lhs), let right = UUID(uuidString: rhs) { return left == right }
        return lhs == rhs
    }
}

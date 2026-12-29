import Foundation
import LocusKit

// PalaceBridge.buildChromaFrame, the guarded CaptureFrame builder for one chroma row.
extension PalaceBridge {

    // MARK: - Batch frame builder

    /// Apply the three import guards and build a `CaptureFrame` for the chroma
    /// row without writing. Returns `nil` (with `report` counters updated for the
    /// skip) when any guard fires. Qualified frames are collected for windowed
    /// `captureBatch` writes, with batches of one isolating typed refusals.
    ///
    /// The caller increments `drawersWritten`/`drawersUpdated`, `fdcUnclassified`
    /// and progress only after capture commits, not when this returns a frame.
    func buildChromaFrame(
        embeddingID: String,
        metadata: [String: String],
        isCloset: Bool,
        existingLineageIDs: Set<UUID>,
        existingSensitivityByLineage: [UUID: AdjectiveSensitivity],
        tombstonedLineageIDs: Set<UUID>,
        existingContentByLineage: [UUID: String],
        existingExportabilityByLineage: [UUID: AdjectiveExportability],
        existingDrawerIDByLineage: [UUID: String],
        presentDrawerIDs: inout [String],
        now: Date,
        report: inout ImportReport
    ) -> (CaptureFrame, isUpdate: Bool)? {
        let content = metadata["chroma:document"] ?? ""
        guard !content.isEmpty else {
            report.itemsSkipped += 1
            return nil
        }
        let lineageID = DrawerMapping.lineageID(forStableSourceKey: embeddingID)
        if tombstonedLineageIDs.contains(lineageID) {
            report.drawersSkippedTombstoned += 1
            return nil
        }
        // Sensitivity floor parsed BEFORE the content-idempotent skip so a
        // re-import of unchanged content that carries a higher sensitivity tier
        // still applies the upgrade.
        let requestedSensitivity = DrawerMapping.sensitivity(fromLabel: metadata["sensitivity"] ?? "") ?? .normal
        let flooredSensitivity: AdjectiveSensitivity
        if let floor = existingSensitivityByLineage[lineageID],
           floor.rawValue > requestedSensitivity.rawValue {
            flooredSensitivity = floor
        } else {
            flooredSensitivity = requestedSensitivity
        }
        let wouldBeExportability = Self.importExportability(
            label: metadata["exportability"], sensitivity: flooredSensitivity)
        let existingTierRaw = existingSensitivityByLineage[lineageID]?.rawValue
        let isSensitivityUpgrade = existingTierRaw.map { flooredSensitivity.rawValue > $0 } ?? false
        let isExportabilityChange = existingExportabilityByLineage[lineageID]
            .map { $0 != wouldBeExportability } ?? false
        if existingContentByLineage[lineageID] == content,
           !isSensitivityUpgrade,
           !isExportabilityChange {
            report.drawersSkippedUnchanged += 1
            if let drawerID = existingDrawerIDByLineage[lineageID] {
                presentDrawerIDs.append(drawerID)
            }
            return nil
        }
        let wing: String? = nonEmpty(metadata["wing"])
        let room = resolveRoom(frontmatter: metadata, wingKey: wing)
        let eventTime: Date? = metadata["filed_at"]
            .flatMap(MemPalaceChromaAdapter.canonicalISO8601(fromMemPalace:))
            .flatMap { parseISO8601($0) }
        let frame = CaptureFrame(
            content: content,
            channel: .importedFile,
            room: room,
            latticeAnchor: LatticeAnchor(udcCode: Self.fallbackUDC),
            addedBy: Self.addedBy,
            embeddingModelID: Self.embeddingModelID,
            sensitivity: flooredSensitivity,
            kind: .prose,
            lineageID: lineageID,
            eventTime: eventTime ?? now,
            // Re-use the exportability derived above (before the skip check).
            exportability: wouldBeExportability,
            wing: wing
        )
        let isUpdate = existingLineageIDs.contains(lineageID)
        return (frame, isUpdate)
    }
}

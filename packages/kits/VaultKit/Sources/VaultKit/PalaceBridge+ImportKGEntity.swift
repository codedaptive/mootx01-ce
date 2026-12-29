import Foundation
import GeniusLocusKit
import LocusKit

// PalaceBridge.importKGEntity, the guarded import of one KG entity as a knowledge_graph drawer.
extension PalaceBridge {

    // MARK: - KG entity import

    func importKGEntity(
        id: String,
        name: String,
        createdAt: String?,
        handle: EstateHandle,
        existingLineageIDs: Set<UUID>,
        existingSensitivityByLineage: [UUID: AdjectiveSensitivity],
        tombstonedLineageIDs: Set<UUID>,
        existingContentByLineage: [UUID: String],
        existingDrawerIDByLineage: [UUID: String],
        now: Date,
        report: inout ImportReport
    ) async throws -> String? {
        let content = name.isEmpty ? id : name
        let lineageID = DrawerMapping.lineageID(forStableSourceKey: id)

        if tombstonedLineageIDs.contains(lineageID) {
            report.drawersSkippedTombstoned += 1
            return nil
        }
        if existingContentByLineage[lineageID] == content {
            report.drawersSkippedUnchanged += 1
            return existingDrawerIDByLineage[lineageID]
        }

        let eventTime: Date? = createdAt
            .flatMap(MemPalaceChromaAdapter.canonicalISO8601(fromMemPalace:))
            .flatMap { parseISO8601($0) }

        let sensitivity = existingSensitivityByLineage[lineageID] ?? .normal

        let frame = CaptureFrame(
            content: content,
            channel: .importedFile,
            room: "knowledge_graph/entities",
            latticeAnchor: LatticeAnchor(udcCode: Self.fallbackUDC),
            addedBy: Self.addedBy,
            embeddingModelID: Self.embeddingModelID,
            sensitivity: sensitivity,
            kind: .prose,
            lineageID: lineageID,
            eventTime: eventTime ?? now,
            exportability: Self.importExportability(label: nil, sensitivity: sensitivity),
            wing: "knowledge_graph"
        )

        let isUpdate = existingLineageIDs.contains(lineageID)
        let drawer: Drawer
        do {
            drawer = try await kit.capture(handle, frame, now: now)
        } catch {
            guard DrawerMapping.disciplineViolationReason(error) != nil else { throw error }
            if isUpdate {
                report.drawersSkippedPartialWrite += 1
            } else {
                report.itemsSkipped += 1
            }
            return nil
        }

        if isUpdate {
            report.drawersUpdated += 1
        } else {
            report.drawersWritten += 1
        }
        report.fdcUnclassified += 1
        return drawer.id
    }
}

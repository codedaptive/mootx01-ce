import Foundation
import GeniusLocusKit

// VaultBridge.writeImportReceipt, the import audit receipt written to the estate diary.
extension VaultBridge {

    /// Write the import receipt: one diary entry per successful import run.
    /// Same channel and shape rationale as `writeExportReceipt`. Import has
    /// no tier exclusions (arrival is free); the counts mirror `ImportReport`.
    func writeImportReceipt(
        _ report: ImportReport,
        source: String,
        handle: EstateHandle,
        now: Date
    ) async throws {
        let entry = """
        {"operation":"vault-import",\
        "source":\(Self.jsonString(source)),\
        "drawersWritten":\(report.drawersWritten),\
        "drawersUpdated":\(report.drawersUpdated),\
        "itemsSkipped":\(report.itemsSkipped),\
        "tunnelsCreated":\(report.tunnelsCreated),\
        "drawersSkippedPartialWrite":\(report.drawersSkippedPartialWrite),\
        "occurredAt":"\(OccurredAt(date: now).iso8601)"}
        """
        try await writeReceipt(entry, handle: handle, now: now)
    }
}

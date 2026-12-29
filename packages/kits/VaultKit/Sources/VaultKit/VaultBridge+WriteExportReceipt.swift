import Foundation
import GeniusLocusKit

// VaultBridge.writeExportReceipt, the export audit receipt written to the estate diary.
extension VaultBridge {

    /// Write the export receipt: one diary entry per successful export run
    /// (data-movement privacy tiers — "every bulk operation writes an audit receipt:
    /// what left, where, when, how many"). The bitmap-audit trail is per-row
    /// and cannot carry an estate-level payload, so receipts use the diary —
    /// the estate-level event log whose `migration` event class exists for
    /// exactly this.
    ///
    /// The entry body is canonical JSON with a fixed key order, identical across ports.
    func writeExportReceipt(
        _ report: ExportReport,
        destination: String,
        handle: EstateHandle,
        now: Date
    ) async throws {
        let entry = """
        {"operation":"vault-export","scope":"\(report.scope.rawValue)",\
        "destination":\(Self.jsonString(destination)),\
        "notesExported":\(report.notesExported),\
        "excludedSecretTier":\(report.excludedSecretTier),\
        "excludedPrivateTier":\(report.excludedPrivateTier),\
        "occurredAt":"\(OccurredAt(date: now).iso8601)"}
        """
        try await writeReceipt(entry, handle: handle, now: now)
    }
}

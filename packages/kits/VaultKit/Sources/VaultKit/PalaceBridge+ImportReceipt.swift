import Foundation
import GeniusLocusKit
import LocusKit

// PalaceBridge.writeImportReceipt, the audit diary entry filed after an import, and its JSON string encoder.
extension PalaceBridge {

    // MARK: - Audit receipt

    func writeImportReceipt(
        _ report: ImportReport,
        source: String,
        handle: EstateHandle,
        now: Date
    ) async throws {
        let entry = """
        {"operation":"palace-bridge-import",\
        "source":\(jsonString(source)),\
        "drawersWritten":\(report.drawersWritten),\
        "drawersUpdated":\(report.drawersUpdated),\
        "itemsSkipped":\(report.itemsSkipped),\
        "tunnelsCreated":\(report.tunnelsCreated),\
        "drawersSkippedPartialWrite":\(report.drawersSkippedPartialWrite),\
        "occurredAt":"\(OccurredAt(date: now).iso8601)"}
        """
        try await kit.addDiaryEntry(in: handle, DiaryEntry(
            agentName: VaultBridge.receiptAgentName,
            entry: entry,
            topic: "vault-receipt",
            wing: "wing_vaultkit",
            room: "receipts",
            filedAt: now,
            // Receipts carry no embedding; non-empty model id is required by schema.
            embeddingModelID: "no-embedding",
            operationalBitmap: VaultBridge.receiptBitmap
        ), now: now)
    }

    /// Minimal JSON string encoder for receipt fields (RFC 8259 escaping).
    private func jsonString(_ s: String) -> String {
        var out = "\""
        for ch in s.unicodeScalars {
            switch ch {
            case "\"": out += "\\\""
            case "\\": out += "\\\\"
            case "\n": out += "\\n"
            case "\t": out += "\\t"
            case "\r": out += "\\r"
            default:
                if ch.value < 0x20 {
                    out += String(format: "\\u%04x", ch.value)
                } else {
                    out.unicodeScalars.append(ch)
                }
            }
        }
        return out + "\""
    }
}

import Foundation
import LocusKit
import GeniusLocusKit

extension JsonImportBridge {
    // MARK: Phase 8 helpers — receipt + digest

    /// Write the import receipt: one diary entry per successful import run,
    /// in the established receipt shape (same channel, wing/room, and
    /// bitmap as the vault/palace receipts) plus the `seedSha256` field.
    /// The entry body is canonical JSON with a fixed key order, identical across ports.
    func writeImportReceipt(
        _ report: JsonImportReport,
        source: String,
        handle: EstateHandle,
        now: Date
    ) async throws {
        let entry = """
        {"operation":"json-import",\
        "source":\(Self.jsonString(source)),\
        "seedName":\(Self.jsonString(report.seedName)),\
        "drawersWritten":\(report.drawersWritten),\
        "drawersAlreadyPresent":\(report.drawersAlreadyPresent),\
        "factsWritten":\(report.factsWritten),\
        "factsAlreadyPresent":\(report.factsAlreadyPresent),\
        "tunnelsCreated":\(report.tunnelsCreated),\
        "tunnelsAlreadyPresent":\(report.tunnelsAlreadyPresent),\
        "subjectsProvided":\(report.subjectsProvided),\
        "subjectsDebt":\(report.subjectsDebt),\
        "seedSha256":"\(report.seedSha256)",\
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

    /// Minimal JSON string encoder for receipt fields that carry arbitrary
    /// filesystem paths and seed names (quotes/backslashes escaped per
    /// RFC 8259). Same encoding as the VaultBridge/PalaceBridge receipts.
    private static func jsonString(_ s: String) -> String {
        var out = "\""
        for ch in s.unicodeScalars {
            switch ch {
            case "\"": out += "\\\""
            case "\\": out += "\\\\"
            case "\n": out += "\\n"
            case "\r": out += "\\r"
            case "\t": out += "\\t"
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

import Foundation
import MootProductIdentity
import OSLog
import GeniusLocusKit
import LocusKit

// VaultBridge.writeReceipt, files one audit receipt into the estate diary.
extension VaultBridge {

    /// File one receipt into the estate diary through the existing GLK
    /// write surface. `filedAt` carries the caller-supplied `now` so the
    /// receipt is deterministic and queryable by time.
    func writeReceipt(_ entry: String, handle: EstateHandle, now: Date) async throws {
        try await kit.addDiaryEntry(in: handle, DiaryEntry(
            agentName: Self.receiptAgentName,
            entry: entry,
            topic: "vault-receipt",
            wing: "wing_vaultkit",
            room: "receipts",
            filedAt: now,
            // Receipts carry no embedding; the storage layer requires a
            // non-empty model id (same convention as the dreaming daemon).
            embeddingModelID: "no-embedding",
            operationalBitmap: Self.receiptBitmap
        ), now: now)
    }
}

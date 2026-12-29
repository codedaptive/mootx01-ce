import LocusKit

// VaultBridge.receiptBitmap, the diary operational bitmap audit receipts are filed with.
extension VaultBridge {

    /// Diary operational bitmap for a bulk-operation receipt, per spec § 5.6:
    /// `DiaryEventClass.migration` (bits 0–3 — "data migrated in or out of
    /// the estate"), `DiarySeverity.info` (bits 4–6), and
    /// `DiaryActorClass.migrationTool` (bits 7–9). Standalone batch
    /// membership and no follow-up flag (both zero).
    static let receiptBitmap: Int64 =
        Int64(DiaryEventClass.migration.rawValue)
        | (Int64(DiarySeverity.info.rawValue) << 4)
        | (Int64(DiaryActorClass.migrationTool.rawValue) << 7)
}

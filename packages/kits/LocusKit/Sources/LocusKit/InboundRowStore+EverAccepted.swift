import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

extension InboundRowStore {
    // MARK: S-3 at the seam (LOCUSKIT_SPEC § S-3)

    /// The held rows an inbound drawer row would erase: the predicate on its
    /// `id`, in every spelling (`StoragePredicate.idEq`, so a peer cannot
    /// reach a held drawer through another letter case), when the row is a
    /// drawer that carries either erase marker: a sent state
    /// (`adjectiveBitmap` bits 0-5) of tombstoned, which only an expunge
    /// writes, or a non-null `tombstonedAt`, under any letter case of the key
    /// (SQLite column names are case-insensitive). Every reader that hides a
    /// gone drawer reads `tombstonedAt`, so it is an erase marker on its own
    /// Nil for any other row.
    static func expungedDrawer(table: String, _ values: [String: TypedValue]) -> StoragePredicate? {
        guard table == "drawers", let id = values["id"] else { return nil }
        let tombstonedState: Bool
        switch values["adjectiveBitmap"] {
        case .int(let bits)?, .bitmap(let bits)?: tombstonedState = bits & 63 == Int64(State.tombstoned.rawValue)
        default: tombstonedState = false
        }
        let stampsTombstone = values.contains { key, value in
            key.lowercased() == "tombstonedat" && value != .null
        }
        guard tombstonedState || stampsTombstone else { return nil }
        let column = Column(table: "drawers", name: "id")
        switch id {
        case .text(let text): return .idEq(column, text)
        case .uuid(let uuid): return .idEq(column, uuid)
        default: return .eq(column, id)
        }
    }

    /// Refuse a peer's erase when any drawer `predicate` matches on `rows`
    /// was ever accepted (LOCUSKIT_SPEC § S-3): its state is accepted now,
    /// operational bit 31 is set, or `auditLog` (this device's, which does not
    /// sync) holds an event whose before or after state is accepted. A row
    /// already gone here (state tombstoned, or `tombstonedAt` set) is skipped,
    /// as the local expunge skips a tombstoned target: its content is gone.
    /// Every match is read (no limit), because the predicate names the key in
    /// more than one form. Reads go through `rows`, the transaction's when the
    /// caller holds one.
    static func refuseEraseOfEverAccepted(matching predicate: StoragePredicate,
                                                  rows: any RowStore, auditLog: any AuditLog) async throws {
        let held = try await rows.query(table: "drawers", where: predicate, orderBy: [],
                                        limit: nil, offset: nil)
        for row in held {
            let adjective = storedAdjective(row) ?? 0
            guard adjective & 63 != Int64(State.tombstoned.rawValue) else { continue }
            if let stamp = row["tombstonedAt"], stamp != .null { continue }
            let operational: Int64
            switch row["operationalBitmap"] {
            case .int(let bits)?, .bitmap(let bits)?: operational = bits
            default: operational = 0
            }
            let rowID: UUID?
            switch row["id"] {
            case .text(let text)?: rowID = UUID(uuidString: text)
            case .uuid(let uuid)?: rowID = uuid
            default: rowID = nil
            }
            if try await DrawerStore.wasEverAccepted(adjective: adjective, operational: operational,
                                                     rowID: rowID, auditLog: auditLog) {
                inboundSyncLog.info("inbound erase refused: the drawer was ever accepted (S-3)")
                throw StorageError.constraintViolation(detail: InboundSyncStorage.everAcceptedEraseRefusal)
            }
        }
    }
}

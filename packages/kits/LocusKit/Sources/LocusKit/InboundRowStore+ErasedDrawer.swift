import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

extension InboundRowStore {
    // MARK: R-7 at the seam: no write to an erased drawer

    /// The `erasure_ledger` key of a peer's erase: an inbound erase marker's
    /// sent `id`, or a tombstoned row's stored `id`. A text id verbatim, a
    /// uuid by its `uuidString`; the R-7 check reads the ledger by every
    /// spelling, so the entry refuses the id under either letter case. An id
    /// of any other type (or none) cannot be held in the ledger's text column
    /// under the key R-7 reads it by, so the erase is refused, fail closed,
    /// before anything is written, with `StorageError.typeMismatch` on `id`,
    /// expected text. Drawer ids are text, so no peer sends another type.
    static func ledgerID(_ id: TypedValue?) throws -> String {
        switch id {
        case .text(let text)?: return text
        case .uuid(let uuid)?: return uuid.uuidString
        default:
            inboundSyncLog.info("inbound erase refused: the drawer id cannot be held in the erasure ledger (R-7)")
            throw StorageError.typeMismatch(column: "id", expected: .text, actual: id?.typeDescription ?? "absent")
        }
    }

    /// The `erasure_ledger` predicate for `drawerID`, every spelling
    /// (`StoragePredicate.idEq`, LOCUSKIT_SPEC § ID binding).
    static func ledgerKey(_ drawerID: String) -> StoragePredicate {
        .idEq(Column(table: ErasureLedgerTables.ledger, name: "drawer_id"), drawerID)
    }

    /// Whether a stored drawers row is gone here: its state
    /// (`adjectiveBitmap` bits 0-5) is tombstoned, which only an expunge
    /// writes, or its `tombstonedAt` is set. Both are the marks a local
    /// expunge and a peer's applied erase leave.
    static func isTombstoned(_ row: StorageRow) -> Bool {
        let tombstonedState = (storedAdjective(row) ?? 0) & 63 == Int64(State.tombstoned.rawValue)
        let stamped = row["tombstonedAt"].map { $0 != .null } ?? false
        return tombstonedState || stamped
    }

    /// Refuse an inbound drawers row whose drawer this device has erased
    /// (LOCUSKIT_SPEC § R-7). Erased means either of:
    /// - the id is in `erasure_ledger`, which the local expunge writes with
    ///   the stored row's id and a peer's erase writes as sent, so the ledger is
    ///   read by every spelling of the sent id (`StoragePredicate.idEq`,
    ///   LOCUSKIT_SPEC § ID binding);
    /// - a held drawers row with the id, in any spelling, is tombstoned
    ///   (`isTombstoned`). This covers a peer's erase that left the row tombstoned
    ///   with no ledger entry, and a row tombstoned on a storage with no ledger
    ///   table. Every match is read (no limit), because the predicate names the key
    ///   in more than one form.
    ///
    /// The sync engine's HLC is record metadata, not a drawers column, so the
    /// refusal cannot depend on it: a newer peer copy, an older one, and an
    /// erase marker for the already erased drawer are all refused. The row's
    /// `id` is read under that exact key: a drawers row that sends `id` under
    /// another letter case was refused earlier, by
    /// `FactSourceRegrade.refuseCaseVariantColumns` in `regradePlan`. A row
    /// with no `id` names no drawer and is left to the write. Reads go through
    /// `rows`, the transaction's, so the check and the write commit together;
    /// the ledger is read only when `ledgerPresent` (`ledgerHolds`).
    static func refuseWriteToErasedDrawer(_ values: [String: TypedValue],
                                                  rows: any RowStore, ledgerPresent: Bool) async throws {
        guard let id = values["id"] else { return }
        let drawerColumn = Column(table: "drawers", name: "id")
        let ledgerColumn = Column(table: ErasureLedgerTables.ledger, name: "drawer_id")
        let drawerKey: StoragePredicate
        let ledgerKey: StoragePredicate
        switch id {
        case .text(let text):
            drawerKey = .idEq(drawerColumn, text)
            ledgerKey = .idEq(ledgerColumn, text)
        case .uuid(let uuid):
            drawerKey = .idEq(drawerColumn, uuid)
            ledgerKey = .idEq(ledgerColumn, uuid)
        default:
            // No writer produces an id of this type; matched as sent, as S-3 does.
            drawerKey = .eq(drawerColumn, id)
            ledgerKey = .eq(ledgerColumn, id)
        }
        if try await ledgerHolds(ledgerKey, rows: rows, ledgerPresent: ledgerPresent) { throw erasedDrawerRefusal() }
        let held = try await rows.query(table: "drawers", where: drawerKey, orderBy: [],
                                        limit: nil, offset: nil)
        if held.contains(where: isTombstoned) { throw erasedDrawerRefusal() }
    }

    /// Whether `erasure_ledger` holds a row `key` matches, read on `rows`.
    /// `ledgerPresent` is the base's answer to `tableExists`, asked before
    /// the transaction `rows` belongs to opened (rule 6e). A storage whose
    /// schema declares no `erasure_ledger` (the seam wraps any base, and a
    /// test or a non-LocusKit schema may lack the table) holds no ledger: no
    /// query is issued and nothing reads as ledgered; the tombstone check
    /// still runs. With the table present every query error propagates,
    /// whatever its text (settled rule S-205), so the write is refused
    /// rather than admitted unchecked. The same holds on every backend.
    static func ledgerHolds(_ key: StoragePredicate, rows: any RowStore,
                                    ledgerPresent: Bool) async throws -> Bool {
        guard ledgerPresent else { return false }
        return try await !rows.query(table: ErasureLedgerTables.ledger, where: key, orderBy: [],
                                     limit: 1, offset: nil).isEmpty
    }

    /// The R-7 refusal, logged without the drawer id or any content.
    private static func erasedDrawerRefusal() -> StorageError {
        inboundSyncLog.info("inbound write refused: the drawer was erased on this device (R-7)")
        return .constraintViolation(detail: InboundSyncStorage.erasedDrawerWriteRefusal)
    }
}

import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

extension InboundRowStore {
    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        guard table == "drawers" else { return try await base.deleteSync(table: table, where: predicate) }
        let instant = now()
        switch scope {
        case .direct(let owner):
            let ledgerPresent = try await owner.tableExists(ErasureLedgerTables.ledger)
            return try await owner.transaction(isolation: .serializable) { [self] txn in
                try await Self.refuseEraseOfEverAccepted(matching: predicate, rows: txn.rowStore,
                                                         auditLog: txn.auditLog)
                try await ledgerTombstonedDrawers(matching: predicate, rows: txn.rowStore,
                                                  ledgerPresent: ledgerPresent, at: instant)
                return try await txn.rowStore.deleteSync(table: table, where: predicate)
            }
        case .transaction(let ledgerPresence):
            let ledgerPresent = try ledgerPresence.get()
            try await Self.refuseEraseOfEverAccepted(matching: predicate, rows: base, auditLog: auditLog)
            try await ledgerTombstonedDrawers(matching: predicate, rows: base, ledgerPresent: ledgerPresent,
                                              at: instant)
            return try await base.deleteSync(table: table, where: predicate)
        }
    }

    private func ledgerTombstonedDrawers(matching predicate: StoragePredicate, rows: any RowStore,
                                         ledgerPresent: Bool, at instant: Date) async throws {
        let held = try await rows.query(table: "drawers", where: predicate, orderBy: [],
                                        limit: nil, offset: nil)
        let ids = try held.filter(Self.isTombstoned).map { try Self.ledgerID($0["id"]) }
        try await record(try await Self.pendingErasures(ids, rows: rows, ledgerPresent: ledgerPresent),
                         rows: rows, at: instant)
    }
}

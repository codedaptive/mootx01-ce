import Foundation
import MootProductIdentity
import OSLog
import PersistenceKit
import SubstrateTypes

extension InboundRowStore {
    // MARK: Sync-tagged writes: the inbound rules

    /// Inbound sync insert: the row is written with its device-local bits
    /// recomputed (`InboundDeviceLocalBits.apply`) and, for a first-time
    /// kg_facts row, its access filed under the stricter of its own and its
    /// held source's (an accepted row that filing tightens is filed contested,
    /// with its demotion event); a drawer row that re-grades its source
    /// re-derives the source's facts in the same transaction; a drawer row for
    /// a drawer erased here is refused (R-7). Each rule may refuse the row.
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await writeSync(table: table, values) { rows, admitted in
            try await rows.insertSync(table: table, values: admitted)
        }
    }

    /// Inbound sync upsert: the same rules as `insertSync`.
    @discardableResult
    func upsertSync(table: String, values: [String: TypedValue],
                    conflictColumns: [String]) async throws -> RowHandle {
        try await writeSync(table: table, values) { rows, admitted in
            try await rows.upsertSync(table: table, values: admitted, conflictColumns: conflictColumns)
        }
    }

    private func writeSync(table: String, _ values: [String: TypedValue],
                           write: @Sendable (any RowStore, [String: TypedValue]) async throws -> RowHandle)
        async throws -> RowHandle {
        let plan = try await regradePlan(table: table, values)
        let filing = try await FactSourceRegrade.normalizedArrival(table: table,
            InboundDeviceLocalBits.apply(table: table, values, rows: base), rows: base)
        let admitted = filing.values
        let erased = Self.expungedDrawer(table: table, values)
        let erasedID = try erased.map { _ in try Self.ledgerID(values["id"]) }
        let drawer = table == "drawers"
        guard plan != nil || filing.demotion != nil || drawer else { return try await write(base, admitted) }
        let instant = now()
        switch scope {
        case .direct(let owner):
            let ledgerPresent = try await drawer ? owner.tableExists(ErasureLedgerTables.ledger) : false
            return try await owner.transaction(isolation: .serializable) { [self] txn in
                if drawer {
                    try await Self.refuseWriteToErasedDrawer(values, rows: txn.rowStore,
                                                             ledgerPresent: ledgerPresent)
                }
                if let erased {
                    try await Self.refuseEraseOfEverAccepted(matching: erased, rows: txn.rowStore,
                                                             auditLog: txn.auditLog)
                }
                let pending = try await Self.pendingErasures(erasedID.map { [$0] } ?? [], rows: txn.rowStore,
                                                             ledgerPresent: ledgerPresent)
                try await record(pending, rows: txn.rowStore, at: instant)
                let handle = try await write(txn.rowStore, admitted)
                try await follow(plan, filing.demotion, rows: txn.rowStore, auditLog: txn.auditLog, at: instant)
                return handle
            }
        case .transaction(let ledgerPresence):
            let ledgerPresent = try drawer ? ledgerPresence.get() : false
            if drawer { try await Self.refuseWriteToErasedDrawer(values, rows: base, ledgerPresent: ledgerPresent) }
            if let erased {
                try await Self.refuseEraseOfEverAccepted(matching: erased, rows: base, auditLog: auditLog)
            }
            let pending = try await Self.pendingErasures(erasedID.map { [$0] } ?? [], rows: base,
                                                         ledgerPresent: ledgerPresent)
            try await record(pending, rows: base, at: instant)
            let handle = try await write(base, admitted)
            try await follow(plan, filing.demotion, rows: base, auditLog: auditLog, at: instant)
            return handle
        }
    }
}

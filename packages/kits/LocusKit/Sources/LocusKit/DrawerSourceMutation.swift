import Foundation
import PersistenceKit

// DrawerStore's source transaction: with a `DrawerSourceMutationObserver`
// installed (DrawerSourceMutationObserver.swift), its drawer writes are shown
// to one `DrawerSourceMutationSession` per transaction. The Estate surface is
// Estate+SourceMutationObserver.swift.

extension DrawerStore {
    public func installSourceMutationObserver(
        backing: any Storage, observer: (any DrawerSourceMutationObserver)?
    ) -> Bool {
        let shared = ObjectIdentifier(storage as AnyObject) == ObjectIdentifier(backing as AnyObject)
        guard shared else { sourceMutationObserver = nil; return false }
        sourceMutationObserver = observer
        return observer != nil
    }
    public var hasSourceMutationObserver: Bool { sourceMutationObserver != nil }

    /// Every source transaction takes the caller's instant for observer
    /// writes and finish. With an observer installed, one session observes
    /// the transaction's drawer changes and finishes on its own rows before
    /// commit; a finish failure rolls back the body and its audit.
    internal func sourceTransaction<T: Sendable>(isolation: IsolationLevel, now: Date,
        _ body: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        let observer = sourceMutationObserver
        return try await storage.transaction(isolation: isolation) { tx in
            guard let observer else { return try await body(tx) }
            let session = observer.makeSession()
            let result = try await body(SourceMutationTransaction(base: tx, session: session, now: now))
            try await session.finish(rows: tx.rowStore, now: now)
            return result
        }
    }
}

private struct SourceMutationTransaction: StorageTransaction {
    let base: any StorageTransaction
    let session: any DrawerSourceMutationSession
    let now: Date
    var rowStore: any RowStore { SourceMutationRows(base: base.rowStore, session: session, now: now) }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
}

private struct SourceMutationRows: RowStore {
    let base: any RowStore
    let session: any DrawerSourceMutationSession
    let now: Date
    private func row(_ id: TypedValue?) async throws -> StorageRow? {
        guard let id else { return nil }
        return try await base.query(table: "drawers", where: .eq(Column(table: "drawers", name: "id"), id), // id-binding: stored-row key; same physical write readback
            orderBy: [], limit: 1, offset: nil).first
    }
    /// Record a change unless it leaves every observed column as it was.
    private func notify(_ before: StorageRow?, _ after: StorageRow?) async throws {
        func bits(_ row: StorageRow?) -> Int64 {
            switch row?["adjectiveBitmap"] { case .bitmap(let n)?, .int(let n)?: return n & 0xfff; default: return 0 }
        }
        if before != nil && after != nil && bits(before) == bits(after)
            && ["content", "parent_node_id", "tombstonedAt"].allSatisfy({ before?[$0] == after?[$0] }) { return }
        try await session.observe(before: before, after: after, rows: base, now: now)
    }
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        let result = try await base.insert(table: table, values: values)
        if table == "drawers" { try await notify(nil, row(values["id"])) }
        return result
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        let before = table == "drawers" ? try await row(values["id"]) : nil
        let result = try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        if table == "drawers" { try await notify(before, row(values["id"])) }
        return result
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        guard table == "drawers", !Set(values.keys).isDisjoint(with: ["content", "parent_node_id", "adjectiveBitmap", "tombstonedAt"]) else {
            return try await base.update(table: table, values: values, where: predicate)
        }
        let before = try await base.query(table: table, where: predicate, orderBy: [], limit: nil, offset: nil)
        let count = try await base.update(table: table, values: values, where: predicate)
        for prior in before { try await notify(prior, row(prior["id"])) }
        return count
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        let before = table == "drawers" ? try await base.query(table: table, where: predicate, orderBy: [], limit: nil, offset: nil) : []
        let count = try await base.delete(table: table, where: predicate)
        for prior in before { try await notify(prior, nil) }
        return count
    }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        let result = try await base.insertSync(table: table, values: values)
        if table == "drawers" { try await notify(nil, row(values["id"])) }
        return result
    }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        let before = table == "drawers" ? try await row(values["id"]) : nil
        let result = try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        if table == "drawers" { try await notify(before, row(values["id"])) }
        return result
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        let before = table == "drawers" ? try await base.query(table: table, where: predicate, orderBy: [], limit: nil, offset: nil) : []
        let count = try await base.deleteSync(table: table, where: predicate)
        for prior in before { try await notify(prior, nil) }
        return count
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int { try await base.count(table: table, where: predicate) }
    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] { try await base.countGrouped(table: table, groupBy: groupBy, where: predicate) }

}

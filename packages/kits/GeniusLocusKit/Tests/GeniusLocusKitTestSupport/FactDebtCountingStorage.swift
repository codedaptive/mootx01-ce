import Foundation
import PersistenceKit

/// Counts full-row kg_facts queries while a fact-debt pass runs.
public final class FactDebtCountingStorage: Storage, @unchecked Sendable {
    private let inner: any Storage
    private let counter = FactDebtReads()
    public init(_ inner: any Storage) { self.inner = inner }
    public var debtPageReads: Int { counter.value }
    public func resetDebtPageReads() { counter.reset() }
    public var configuration: EstateConfiguration { inner.configuration }
    public var rowStore: any RowStore { FactDebtCountingRows(base: inner.rowStore, counter: counter) }
    public var blobStore: any BlobStore { inner.blobStore }
    public var auditLog: any AuditLog { inner.auditLog }
    public var observer: any StorageObserver { inner.observer }
    public var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
    public func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    public func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    public func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    public func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    public func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await inner.schemaLedgerVersion(for: kitID) }
    public func close() async { await inner.close() }
    public func transaction<T: Sendable>(isolation: IsolationLevel,
                                         _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
    public func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    public func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    public func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
    public func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    public func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}

private final class FactDebtReads: @unchecked Sendable {
    private let lock = NSLock()
    private var count = 0
    var value: Int { lock.withLock { count } }
    func reset() { lock.withLock { count = 0 } }
    func record(_ table: String) { if table == "kg_facts" { lock.withLock { count += 1 } } }
}

private struct FactDebtCountingRows: RowStore {
    let base: any RowStore
    let counter: FactDebtReads
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle { try await base.insert(table: table, values: values) }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await base.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int { try await base.delete(table: table, where: predicate) }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle { try await base.insertSync(table: table, values: values) }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int { try await base.deleteSync(table: table, where: predicate) }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        counter.record(table)
        return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int { try await base.count(table: table, where: predicate) }
}

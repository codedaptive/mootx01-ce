import Foundation
import PersistenceKit

final class DerivationResultsWriteFailingStorage: Storage, @unchecked Sendable {
    private let inner: any Storage
    private let lock = NSLock()
    private var failing = false

    init(_ inner: any Storage) { self.inner = inner }

    func failResultWrites(_ enabled: Bool) {
        lock.withLock { failing = enabled }
    }

    private func checkWrite(_ table: String) throws {
        if table == "derivation_results", lock.withLock({ failing }) {
            throw StorageError.appendOnlyViolation(table: table)
        }
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { Rows(base: inner.rowStore, gate: self) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
    var encryptionPending: Bool { inner.encryptionPending }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await inner.schemaLedgerVersion(for: kitID)
    }
    func close() async { await inner.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }

    func transaction<T: Sendable>(isolation: IsolationLevel,
                                  _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await inner.transaction(isolation: isolation) { txn in
            try await block(Transaction(rowStore: Rows(base: txn.rowStore, gate: self),
                                        blobStore: txn.blobStore, auditLog: txn.auditLog))
        }
    }

    private struct Transaction: StorageTransaction {
        let rowStore: any RowStore
        let blobStore: any BlobStore
        let auditLog: any AuditLog
    }

    private struct Rows: RowStore {
        let base: any RowStore
        let gate: DerivationResultsWriteFailingStorage

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try gate.checkWrite(table)
            return try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try gate.checkWrite(table)
            return try await base.delete(table: table, where: predicate)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await base.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            try gate.checkWrite(table)
            return try await base.deleteSync(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            try await base.query(table: table, where: predicate, orderBy: orderBy,
                                 limit: limit, offset: offset, columns: columns)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                              limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
                                            limit: limit, offset: offset, columns: columns)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await base.count(table: table, where: predicate)
        }
        func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
            try await base.countGrouped(table: table, groupBy: groupBy, where: predicate)
        }
    }
}

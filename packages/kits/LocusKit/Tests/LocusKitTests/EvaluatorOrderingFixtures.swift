import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Testing
@testable import LocusKit

enum TieReadError: Error, Equatable { case injected }

final class TieReadProbe: @unchecked Sendable {
    private let lock = NSLock()
    private var active = false
    private var shouldFail = false
    private var recorded: [Set<String>] = []
    var reads: [Set<String>] { lock.withLock { recorded } }

    func start(fail: Bool = false) {
        lock.withLock { recorded = []; active = true; shouldFail = fail }
    }

    func observe(table: String, predicate: StoragePredicate?, columns: [String]?) throws {
        guard table == "drawers", columns == nil, case let .in(column, values) = predicate,
              column.name == "id" else { return }
        let ids = Set(values.compactMap { value -> String? in
            guard case let .text(id) = value else { return nil }
            return id.lowercased()
        })
        let fail = lock.withLock {
            guard active else { return false }
            recorded.append(ids)
            return shouldFail
        }
        if fail { throw TieReadError.injected }
    }
}

final class TieReadStorage: Storage, Sendable {
    let inner: any Storage
    let probe = TieReadProbe()
    init(_ inner: any Storage) { self.inner = inner }
    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { TieReadRows(base: inner.rowStore, probe: probe) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
    var encryptionPending: Bool { inner.encryptionPending }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await inner.openExistingForUpgrade(schema: schema) }
    func databaseHasUserTables() async throws -> Bool { try await inner.databaseHasUserTables() }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await inner.schemaLedgerVersion(for: kitID)
    }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel,
                                  _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await inner.withBulkWrites(body)
    }
    func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T {
        try await inner.withDeferredCheckpoints(walPages: walPages, body)
    }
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
}

struct TieReadRows: RowStore {
    let base: any RowStore
    let probe: TieReadProbe
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await base.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.delete(table: table, where: predicate)
    }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.insertSync(table: table, values: values)
    }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.deleteSync(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try probe.observe(table: table, predicate: predicate, columns: nil)
        return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try probe.observe(table: table, predicate: predicate, columns: columns)
        return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try probe.observe(table: table, predicate: predicate, columns: columns)
        return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await base.count(table: table, where: predicate)
    }
}

// NthQueryFaultingStorage.swift
//
// A GLK test-local `Storage` decorator that lets the first `passCount` queries
// on one table through and fails every later one. PersistenceKit's
// `FaultingStorage` fails every query once armed; the vector-similarity
// neighbour-read gate needs the probe read to pass and the neighbour read to
// fail, so it counts. The Rust twin is `TombstoneFault` with `Fault::Nth` in
// rust/tests/recall_tombstone_filter.rs.

import Foundation
import PersistenceKit
import PersistenceKitTestSupport

/// Shared, lock-protected query counter for one table.
final class NthQueryCounter: @unchecked Sendable {
    private let lock = NSLock()
    private let table: String
    private let passCount: Int
    private let error: StorageError
    private var seen = 0

    /// Pass the first `passCount` queries on `table`; throw `error` on the rest.
    init(table: String, passCount: Int, error: StorageError) {
        self.table = table
        self.passCount = passCount
        self.error = error
    }

    /// The number of queries on the target table so far, failed ones included.
    var queries: Int {
        lock.lock()
        defer { lock.unlock() }
        return seen
    }

    /// Count a query on `table`; returns the error when this query must fail.
    func tick(table: String) -> StorageError? {
        guard table == self.table else { return nil }
        lock.lock()
        defer { lock.unlock() }
        seen += 1
        return seen > passCount ? error : nil
    }
}

/// A forwarding `RowStore` whose queries on the counter's table fail after the
/// first `passCount`. Every write forwards unchanged.
private final class NthQueryRowStore: RowStore, @unchecked Sendable {
    private let inner: any RowStore
    private let counter: NthQueryCounter

    init(wrapping inner: any RowStore, counter: NthQueryCounter) {
        self.inner = inner
        self.counter = counter
    }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }

    func upsert(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func update(
        table: String, values: [String: TypedValue], where predicate: StoragePredicate
    ) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }

    @discardableResult
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        if let err = counter.tick(table: table) { throw err }
        return try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> [StorageRow] {
        if let err = counter.tick(table: table) { throw err }
        return try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }

    func querySkipCorrupt(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        if let err = counter.tick(table: table) { throw err }
        return try await inner.querySkipCorrupt(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insertSync(table: table, values: values)
    }

    func upsertSync(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.deleteSync(table: table, where: predicate)
    }
}

/// A forwarding `Storage` whose row stores, the transaction's included, count
/// queries on one table through an `NthQueryCounter`.
final class NthQueryFaultingStorage: Storage, @unchecked Sendable {
    private let inner: any Storage
    private let counter: NthQueryCounter

    /// Wrap an opened `inner` backend with `counter`.
    init(wrapping inner: any Storage, counter: NthQueryCounter) {
        self.inner = inner
        self.counter = counter
    }

    var configuration: EstateConfiguration { inner.configuration }
    var encryptionPending: Bool { inner.encryptionPending }
    var rowStore: any RowStore { NthQueryRowStore(wrapping: inner.rowStore, counter: counter) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await inner.schemaLedgerVersion(for: kitID) }
    func close() async { await inner.close() }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation) { [counter] txn in
            try await block(DecoratedTransaction(
                rowStore: NthQueryRowStore(wrapping: txn.rowStore, counter: counter), base: txn))
        }
    }

    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }

    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }

    func renameSchemaKit(
        from oldKitID: String, to newKitID: String
    ) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}

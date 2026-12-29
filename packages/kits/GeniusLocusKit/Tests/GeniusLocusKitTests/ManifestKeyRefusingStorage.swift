// ManifestKeyRefusingStorage.swift
//
// A GLK test-local `Storage` decorator that refuses every insert or upsert of
// one manifest key, with a marker error, and forwards everything else,
// its configuration included, so a token minted for the wrapped database
// matches it. The provision stamp-order gate uses it to fail provision's Step
// 2a write (the `embedding_provider` key) on a new SQLite source with no fault
// planted in the database file. The Rust twin plants a trigger instead
// (`abort_embedding_provider_writes` in
// rust/tests/estate_format_wire_guard_tests.rs) on the store it built after
// taking the token.

import Foundation
import PersistenceKit
import PersistenceKitTestSupport

/// A forwarding `RowStore` that refuses writes of `key` to the `manifest` table.
private final class ManifestKeyRefusingRowStore: RowStore, @unchecked Sendable {
    private let inner: any RowStore
    private let key: String
    private let marker: String

    init(wrapping inner: any RowStore, key: String, marker: String) {
        self.inner = inner
        self.key = key
        self.marker = marker
    }

    private func refuse(_ table: String, _ values: [String: TypedValue]) throws {
        if table == "manifest", values["key"] == .text(key) {
            throw StorageError.backendUnavailable(reason: marker)
        }
    }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try refuse(table, values)
        return try await inner.insert(table: table, values: values)
    }

    func upsert(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try refuse(table, values)
        return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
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
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> [StorageRow] {
        try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }

    func querySkipCorrupt(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        try await inner.querySkipCorrupt(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try refuse(table, values)
        return try await inner.insertSync(table: table, values: values)
    }

    func upsertSync(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try refuse(table, values)
        return try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.deleteSync(table: table, where: predicate)
    }
}

/// A forwarding `Storage` whose row stores, the transaction's included, refuse
/// writes of one manifest key with `StorageError.backendUnavailable(reason: marker)`.
final class ManifestKeyRefusingStorage: Storage, @unchecked Sendable {
    private let inner: any Storage
    private let key: String
    private let marker: String

    init(wrapping inner: any Storage, key: String, marker: String) {
        self.inner = inner
        self.key = key
        self.marker = marker
    }

    var configuration: EstateConfiguration { inner.configuration }
    var encryptionPending: Bool { inner.encryptionPending }
    var rowStore: any RowStore { ManifestKeyRefusingRowStore(wrapping: inner.rowStore, key: key, marker: marker) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await inner.schemaLedgerVersion(for: kitID) }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func close() async { await inner.close() }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation) { [key, marker] txn in
            try await block(DecoratedTransaction(
                rowStore: ManifestKeyRefusingRowStore(wrapping: txn.rowStore, key: key, marker: marker), base: txn))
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

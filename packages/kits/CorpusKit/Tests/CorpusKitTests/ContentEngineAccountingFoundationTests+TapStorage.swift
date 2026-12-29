// Past 150 lines: the tapping storage decorator for ContentEngineAccountingFoundationTests's tests; one file keeps the decorator whole.

import CorpusKitProviders
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SubstrateTypes
import Testing
@testable import CorpusKit
import CorpusKitTestSupport

extension ContentEngineAccountingFoundationTests {
    // MARK: - Storage decorator

    /// Faults the decorator injects. Equatable so tests can name the exact fault.
    enum TapFault: Error, Sendable, Equatable {
        case outerHandleRefused(String)
        case readFailed(table: String)
        case deleteFailed(table: String)
    }

    /// Ordered log of the Storage-level calls and row operations a test observes.
    final class TapEvents: @unchecked Sendable {
        private let lock = NSLock()
        private var entries: [String] = []

        func record(_ entry: String) {
            lock.withLock { entries.append(entry) }
        }

        var all: [String] {
            lock.withLock { entries }
        }

        func clear() {
            lock.withLock { entries.removeAll() }
        }
    }

    /// Test-only decorator over a real SQLite storage.
    ///
    /// It logs every Storage-level call and row operation. With `outerHandleRefuses`
    /// set, every operation on the outer `rowStore` throws, while a transaction's own
    /// handle stays real. `failReadTable` and `failDeleteTable` inject faults on one
    /// named table, on both handles.
    final class TapStorage: Storage, @unchecked Sendable {
        let inner: any Storage
        let events = TapEvents()
        var outerHandleRefuses = false
        var failReadTable: String?
        var failDeleteTable: String?

        init(wrapping inner: any Storage) {
            self.inner = inner
        }

        var configuration: EstateConfiguration { inner.configuration }
        var encryptionPending: Bool { inner.encryptionPending }
        var rowStore: any RowStore { TapRowStore(inner: inner.rowStore, owner: self, isOuter: true) }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
        var observer: any StorageObserver { inner.observer }
        var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }

        func open(schema: SchemaDeclaration) async throws {
            events.record("open")
            try await inner.open(schema: schema)
        }

        func openExisting(schema: SchemaDeclaration) async throws {
            events.record("openExisting")
            try await inner.openExisting(schema: schema)
        }

        func tableExists(_ name: String) async throws -> Bool {
            events.record("tableExists \(name)")
            return try await inner.tableExists(name)
        }

        func hasNoTables() async throws -> Bool {
            events.record("hasNoTables")
            return try await inner.hasNoTables()
        }

        func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
            events.record("schemaLedgerVersion \(kitID)")
            return try await inner.schemaLedgerVersion(for: kitID)
        }

        func close() async {
            await inner.close()
        }

        func transaction<T: Sendable>(
            isolation: IsolationLevel,
            _ block: @Sendable (any StorageTransaction) async throws -> T
        ) async throws -> T {
            events.record("transaction")
            return try await inner.transaction(isolation: isolation) { [self] txn in
                try await block(DecoratedTransaction(
                    rowStore: TapRowStore(inner: txn.rowStore, owner: self, isOuter: false),
                    base: txn))
            }
        }

        func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
            try await inner.captureInventorySnapshot(limits: limits)
        }

        func currentSchemaVersion() async throws -> Int {
            try await inner.currentSchemaVersion()
        }

        func currentSchemaVersion(for kitID: String) async throws -> Int {
            try await inner.currentSchemaVersion(for: kitID)
        }

        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
            try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
        }

        func migrate(to schema: SchemaDeclaration) async throws {
            events.record("migrate \(schema.kitID)")
            try await inner.migrate(to: schema)
        }
    }

    /// The row handle the decorator hands out: outer or transaction-scoped.
    struct TapRowStore: RowStore {
        let inner: any RowStore
        let owner: TapStorage
        let isOuter: Bool

        private func admit(_ operation: String) throws {
            owner.events.record(operation)
            if isOuter && owner.outerHandleRefuses {
                throw TapFault.outerHandleRefused(operation)
            }
        }

        private func admitRead(_ table: String) throws {
            try admit("read \(table)")
            if owner.failReadTable == table {
                throw TapFault.readFailed(table: table)
            }
        }

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try admit("insert \(table)")
            return try await inner.insert(table: table, values: values)
        }

        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try admit("upsert \(table)")
            return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }

        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try admit("update \(table)")
            return try await inner.update(table: table, values: values, where: predicate)
        }

        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try admit("delete \(table)")
            if owner.failDeleteTable == table {
                throw TapFault.deleteFailed(table: table)
            }
            return try await inner.delete(table: table, where: predicate)
        }

        func query(
            table: String,
            where predicate: StoragePredicate?,
            orderBy: [OrderClause],
            limit: Int?,
            offset: Int?
        ) async throws -> [StorageRow] {
            try admitRead(table)
            return try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }

        func query(
            table: String,
            where predicate: StoragePredicate?,
            orderBy: [OrderClause],
            limit: Int?,
            offset: Int?,
            columns: [String]?
        ) async throws -> [StorageRow] {
            try admitRead(table)
            return try await inner.query(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }

        func querySkipCorrupt(
            table: String,
            where predicate: StoragePredicate?,
            orderBy: [OrderClause],
            limit: Int?,
            offset: Int?,
            columns: [String]?
        ) async throws -> (rows: [StorageRow], skipped: Int) {
            try admitRead(table)
            return try await inner.querySkipCorrupt(
                table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }

        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try admitRead(table)
            return try await inner.count(table: table, where: predicate)
        }

        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try admit("insertSync \(table)")
            return try await inner.insertSync(table: table, values: values)
        }

        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try admit("upsertSync \(table)")
            return try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }

        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            try admit("deleteSync \(table)")
            return try await inner.deleteSync(table: table, where: predicate)
        }
    }

    /// A SQLite estate with the given schemas migrated, wrapped in the decorator.
    static func migratedStorage(_ schemas: SchemaDeclaration...) async throws -> TapStorage {
        let inner = try makeScratchStorage()
        for schema in schemas {
            try await inner.migrate(to: schema)
        }
        return TapStorage(wrapping: inner)
    }

    /// True for the only operations the nonmutating marker reader may perform.
    func isReadOnlyReaderEvent(_ event: String) -> Bool {
        event.hasPrefix("schemaLedgerVersion ") || event == "read corpus_ingest_checkpoints"
    }
}

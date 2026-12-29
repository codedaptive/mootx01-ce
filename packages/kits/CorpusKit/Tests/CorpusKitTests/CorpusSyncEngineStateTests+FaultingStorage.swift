// Past 150 lines: the faulting storage double for CorpusSyncEngineStateTests's tests; one file keeps the double whole.

import ConvergenceKit
import ConvergenceKitFederation
import CorpusKitTestSupport
import EngramLib
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import SubstrateTypes
import SynapseKit
import Testing

import CorpusKit

extension CorpusSyncEngineStateTests {
    /// A test Storage wrapper. It forwards everything to `base`, counts every write
    /// attempt per table, and fails every write to one armed table with
    /// `StorageError.backendUnavailable` (an operational error, not a constraint
    /// violation). With nothing armed it is a pure write spy. Writes inside
    /// transactions are wrapped too. It also records the predicate of every delete-sync.
    final class FaultingStorage: Storage, @unchecked Sendable {
        // @unchecked: `base` is any Storage (Sendable by protocol); the armed table, the
        // fault count, the write counts and the delete predicates are guarded by `lock`.
        private let base: any Storage
        private let lock = NSLock()
        private var armedTable: String?
        private var faults = 0
        private var writes: [String: Int] = [:]
        private var deletePredicates: [String: [StoragePredicate]] = [:]

        init(wrapping base: any Storage) {
            self.base = base
        }

        /// The writes refused so far.
        var faultCount: Int {
            lock.lock()
            defer { lock.unlock() }
            return faults
        }

        /// The write attempts to `table` so far, refused or not.
        func writeCount(to table: String) -> Int {
            lock.lock()
            defer { lock.unlock() }
            return writes[table, default: 0]
        }

        /// The predicates of the delete-sync calls to `table` so far, refused or not, in order.
        func deleteSyncPredicates(on table: String) -> [StoragePredicate] {
            lock.lock()
            defer { lock.unlock() }
            return deletePredicates[table, default: []]
        }

        func arm(table: String) {
            lock.lock()
            defer { lock.unlock() }
            armedTable = table
        }

        func disarm() {
            lock.lock()
            defer { lock.unlock() }
            armedTable = nil
        }

        /// Records a write attempt to `table`, and throws for an armed table (counted as a fault).
        fileprivate func admitWrite(_ table: String) throws {
            lock.lock()
            defer { lock.unlock() }
            writes[table, default: 0] += 1
            guard armedTable == table else { return }
            faults += 1
            throw StorageError.backendUnavailable(reason: "test fault on \(table)")
        }

        /// Records a delete-sync to `table` with its predicate, then admits it as a write.
        fileprivate func admitDeleteSync(_ table: String, _ predicate: StoragePredicate) throws {
            recordDeleteSync(table, predicate)
            try admitWrite(table)
        }

        private func recordDeleteSync(_ table: String, _ predicate: StoragePredicate) {
            lock.lock()
            defer { lock.unlock() }
            deletePredicates[table, default: []].append(predicate)
        }

        var configuration: EstateConfiguration { base.configuration }

        var rowStore: any RowStore { FaultingRowStore(base: base.rowStore, owner: self) }

        var blobStore: any BlobStore { base.blobStore }
        var auditLog: any AuditLog { base.auditLog }
        var observer: any StorageObserver { base.observer }

        var datasetStore: any DatasetStore {
            get throws { try base.datasetStore }
        }

        var encryptionPending: Bool { base.encryptionPending }

        func open(schema: SchemaDeclaration) async throws {
            try await base.open(schema: schema)
        }

        func openExisting(schema: SchemaDeclaration) async throws {
            try await base.openExisting(schema: schema)
        }

        func tableExists(_ name: String) async throws -> Bool {
            try await base.tableExists(name)
        }

        func close() async { await base.close() }

        func transaction<T: Sendable>(
            isolation: IsolationLevel,
            _ block: @Sendable (any StorageTransaction) async throws -> T
        ) async throws -> T {
            let owner = self
            return try await base.transaction(isolation: isolation) { txn in
                try await block(FaultingTransaction(
                    rowStore: FaultingRowStore(base: txn.rowStore, owner: owner),
                    blobStore: txn.blobStore,
                    auditLog: txn.auditLog))
            }
        }

        func withBulkWrites<T: Sendable>(
            _ body: @Sendable () async throws -> T
        ) async throws -> T {
            try await base.withBulkWrites(body)
        }

        func withDeferredCheckpoints<T: Sendable>(
            walPages: Int, _ body: @Sendable () async throws -> T
        ) async throws -> T {
            try await base.withDeferredCheckpoints(walPages: walPages, body)
        }

        func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
            try await base.captureInventorySnapshot(limits: limits)
        }

        func currentSchemaVersion() async throws -> Int {
            try await base.currentSchemaVersion()
        }

        func currentSchemaVersion(for kitID: String) async throws -> Int {
            try await base.currentSchemaVersion(for: kitID)
        }

        func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
            try await base.schemaLedgerVersion(for: kitID)
        }

        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
            try await base.renameSchemaKit(from: oldKitID, to: newKitID)
        }

        func migrate(to schema: SchemaDeclaration) async throws {
            try await base.migrate(to: schema)
        }
    }

    /// The transaction a `FaultingStorage` block receives.
    struct FaultingTransaction: StorageTransaction {
        let rowStore: any RowStore
        let blobStore: any BlobStore
        let auditLog: any AuditLog
    }

    /// The row store of `FaultingStorage`: writes to the armed table are refused
    /// before they reach `base`; every other call forwards.
    struct FaultingRowStore: RowStore {
        let base: any RowStore
        let owner: FaultingStorage

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try owner.admitWrite(table)
            return try await base.insert(table: table, values: values)
        }

        @discardableResult
        func upsert(table: String, values: [String: TypedValue],
                    conflictColumns: [String]) async throws -> RowHandle {
            try owner.admitWrite(table)
            return try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }

        @discardableResult
        func update(table: String, values: [String: TypedValue],
                    where predicate: StoragePredicate) async throws -> Int {
            try owner.admitWrite(table)
            return try await base.update(table: table, values: values, where: predicate)
        }

        @discardableResult
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try owner.admitWrite(table)
            return try await base.delete(table: table, where: predicate)
        }

        func query(table: String, where predicate: StoragePredicate?,
                   orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }

        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await base.count(table: table, where: predicate)
        }

        func querySkipCorrupt(table: String, where predicate: StoragePredicate?,
                              orderBy: [OrderClause], limit: Int?, offset: Int?,
                              columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
                                            limit: limit, offset: offset, columns: columns)
        }

        func query(table: String, where predicate: StoragePredicate?,
                   orderBy: [OrderClause], limit: Int?, offset: Int?,
                   columns: [String]?) async throws -> [StorageRow] {
            try await base.query(table: table, where: predicate, orderBy: orderBy,
                                 limit: limit, offset: offset, columns: columns)
        }

        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try owner.admitWrite(table)
            return try await base.insertSync(table: table, values: values)
        }

        @discardableResult
        func upsertSync(table: String, values: [String: TypedValue],
                        conflictColumns: [String]) async throws -> RowHandle {
            try owner.admitWrite(table)
            return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }

        @discardableResult
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            try owner.admitDeleteSync(table, predicate)
            return try await base.deleteSync(table: table, where: predicate)
        }
    }
}

// RefusingSyncWriteStorage.swift — ConvergenceKitFederationTests
//
// Storage wrapper that refuses sync-tagged writes to `items`; used by FederationRefusedTombstoneTests.

import Foundation
@testable import ConvergenceKitFederation
import ConvergenceKit
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory

/// A storage that refuses sync-tagged writes to the `items` table, on the
/// storage and inside its transactions; everything else forwards to `base`.
/// Every `deleteSync` of `items` fails, with the test's own `Refused` error or
/// a given `StorageError` (`failure`). `upsertSync` and `insertSync` of
/// `items` fail only when `upsertFailure` is set, and then with that error.
final class RefusingSyncWriteStorage: Storage, @unchecked Sendable {
    let base: any Storage
    let failure: StorageError?
    let upsertFailure: StorageError?
    init(base: any Storage, failure: StorageError? = nil, upsertFailure: StorageError? = nil) {
        self.base = base; self.failure = failure; self.upsertFailure = upsertFailure
    }

    struct Refused: Error {}

    struct Rows: RowStore {
        let base: any RowStore
        let failure: StorageError?
        let upsertFailure: StorageError?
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
        /// Fails on the application table only, and only when `upsertFailure`
        /// is set (the `appendOnly` and `localWins` arms insert through here); the engine's
        /// side-table inserts write normally.
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            if table == "items", let upsertFailure { throw upsertFailure }
            return try await base.insertSync(table: table, values: values)
        }
        /// Fails on the application table only, and only when `upsertFailure`
        /// is set; the engine's side-table upserts write normally.
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            if table == "items", let upsertFailure { throw upsertFailure }
            return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        /// Fails on the application table only; the engine's side tables
        /// (the skew queue's own cleanup) delete normally.
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            guard table == "items" else { return try await base.deleteSync(table: table, where: predicate) }
            if let failure { throw failure }
            throw Refused()
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await base.count(table: table, where: predicate)
        }
    }

    struct Transaction: StorageTransaction {
        let rowStore: any RowStore
        let blobStore: any BlobStore
        let auditLog: any AuditLog
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { Rows(base: base.rowStore, failure: failure, upsertFailure: upsertFailure) }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func close() async { await base.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await base.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func transaction<T: Sendable>(isolation: IsolationLevel,
                                  _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await base.transaction(isolation: isolation) { [failure, upsertFailure] txn in
            try await block(Transaction(rowStore: Rows(base: txn.rowStore, failure: failure, upsertFailure: upsertFailure),
                                        blobStore: txn.blobStore, auditLog: txn.auditLog))
        }
    }
}

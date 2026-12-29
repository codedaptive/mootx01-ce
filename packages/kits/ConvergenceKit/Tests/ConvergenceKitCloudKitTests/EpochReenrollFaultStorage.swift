// EpochReenrollFaultStorage.swift
//
// The storage EnableEpochReenrollmentTests uses to fail a remint part way. It
// fails only the transactional `_ck_outbox` deletes that `OutboxStore.remintAll`
// makes, as EpochReenrollFaults decides; setup writes and every other read pass
// through to the base storage.

import Foundation
import CloudKit
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import Testing
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

/// A storage that fails the remint's transactional outbox deletes and forwards
/// everything else to `base`.
final class EpochReenrollFaultStorage: Storage, @unchecked Sendable {
    let base: any Storage
    let faults = EpochReenrollFaults()

    init(base: any Storage) {
        self.base = base
    }

    struct Rows: RowStore {
        let base: any RowStore
        let faults: EpochReenrollFaults
        /// True inside `transaction`, the only place `remintAll` deletes.
        let inTransaction: Bool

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
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                 offset: offset, columns: columns)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                              limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                            offset: offset, columns: columns)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await base.count(table: table, where: predicate)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await base.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            if inTransaction, table == CKSideSchema.outboxTable,
               let fault = await faults.transactionalOutboxDeleteFault() {
                throw fault
            }
            return try await base.deleteSync(table: table, where: predicate)
        }
    }

    struct Transaction: StorageTransaction {
        let rowStore: any RowStore
        let blobStore: any BlobStore
        let auditLog: any AuditLog
    }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { Rows(base: base.rowStore, faults: faults, inTransaction: false) }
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
        try await base.transaction(isolation: isolation) { [faults] txn in
            try await block(Transaction(rowStore: Rows(base: txn.rowStore, faults: faults, inTransaction: true),
                                        blobStore: txn.blobStore, auditLog: txn.auditLog))
        }
    }
}

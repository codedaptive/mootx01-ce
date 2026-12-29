// CorpusErasureFaultStorage.swift
//
// A test Storage wrapper for erasure gates that need one table to fail.
// It forwards every call to `base`. An armed table fails its reads (query, querySkipCorrupt,
// count) or its writes (insert, upsert, update, delete and the Sync forms) with
// `StorageError.backendUnavailable`: an operational error, not a constraint violation.
// It can instead be armed for upserts only. Writes inside transactions are wrapped too.
// Every fault it fires is counted.

import Foundation
import PersistenceKit
import SubstrateTypes

final class CorpusErasureFaultStorage: Storage, @unchecked Sendable {
    // @unchecked: `base` is Sendable by protocol; the armed table and the fault count are guarded by `lock`.
    private let base: any Storage
    private let lock = NSLock()
    private var armedTable: String?
    private var upsertsOnly = false
    private var faults = 0

    init(wrapping base: any Storage) {
        self.base = base
    }

    /// The faults fired so far.
    var faultCount: Int {
        lock.lock()
        defer { lock.unlock() }
        return faults
    }

    /// Fails every read and write to `table` from now on.
    func arm(table: String) {
        lock.lock()
        defer { lock.unlock() }
        armedTable = table
        upsertsOnly = false
    }

    /// Fails upserts to `table` while permitting reads and other operations.
    func armUpserts(table: String) {
        lock.lock()
        defer { lock.unlock() }
        armedTable = table
        upsertsOnly = true
    }

    func disarm() {
        lock.lock()
        defer { lock.unlock() }
        armedTable = nil
    }

    /// Throws for an armed table and counts the fault. Called before every read and write.
    func admit(_ table: String, isUpsert: Bool = false) throws {
        lock.lock()
        defer { lock.unlock() }
        guard armedTable == table, !upsertsOnly || isUpsert else { return }
        faults += 1
        throw StorageError.backendUnavailable(reason: "test fault on \(table)")
    }

    var configuration: EstateConfiguration { base.configuration }

    var rowStore: any RowStore { FaultInjectingRowStore(base: base.rowStore, owner: self) }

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
            try await block(FaultInjectingTransaction(
                rowStore: FaultInjectingRowStore(base: txn.rowStore, owner: owner),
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

/// The transaction a `CorpusErasureFaultStorage` block receives.
private struct FaultInjectingTransaction: StorageTransaction {
    let rowStore: any RowStore
    let blobStore: any BlobStore
    let auditLog: any AuditLog
}

/// The row store of `CorpusErasureFaultStorage`: reads and writes to the armed table are
/// refused before they reach `base`; every other call forwards.
private struct FaultInjectingRowStore: RowStore {
    let base: any RowStore
    let owner: CorpusErasureFaultStorage

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try owner.admit(table)
        return try await base.insert(table: table, values: values)
    }

    @discardableResult
    func upsert(table: String, values: [String: TypedValue],
                conflictColumns: [String]) async throws -> RowHandle {
        try owner.admit(table, isUpsert: true)
        return try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func update(table: String, values: [String: TypedValue],
                where predicate: StoragePredicate) async throws -> Int {
        try owner.admit(table)
        return try await base.update(table: table, values: values, where: predicate)
    }

    @discardableResult
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try owner.admit(table)
        return try await base.delete(table: table, where: predicate)
    }

    func query(table: String, where predicate: StoragePredicate?,
               orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try owner.admit(table)
        return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try owner.admit(table)
        return try await base.count(table: table, where: predicate)
    }

    func querySkipCorrupt(table: String, where predicate: StoragePredicate?,
                          orderBy: [OrderClause], limit: Int?, offset: Int?,
                          columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try owner.admit(table)
        return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
                                               limit: limit, offset: offset, columns: columns)
    }

    func query(table: String, where predicate: StoragePredicate?,
               orderBy: [OrderClause], limit: Int?, offset: Int?,
               columns: [String]?) async throws -> [StorageRow] {
        try owner.admit(table)
        return try await base.query(table: table, where: predicate, orderBy: orderBy,
                                    limit: limit, offset: offset, columns: columns)
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try owner.admit(table)
        return try await base.insertSync(table: table, values: values)
    }

    @discardableResult
    func upsertSync(table: String, values: [String: TypedValue],
                    conflictColumns: [String]) async throws -> RowHandle {
        try owner.admit(table, isUpsert: true)
        return try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try owner.admit(table)
        return try await base.deleteSync(table: table, where: predicate)
    }
}

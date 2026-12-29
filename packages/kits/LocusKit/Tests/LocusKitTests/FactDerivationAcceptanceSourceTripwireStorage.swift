// FactDerivationAcceptanceSourceTripwireStorage.swift

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import LocusKit

/// A row store that forwards to `base` and trips on any armed read of a GLK-owned table.
private struct TripwireRows: RowStore {
    let base: any RowStore
    let log: TripwireLog

    private func check(_ table: String) throws { try log.check(table, owned: GLKOwned.tables.contains(table)) }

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
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try check(table)
        return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try check(table)
        return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                    offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                          limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try check(table)
        return try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit,
                                               offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try check(table)
        return try await base.count(table: table, where: predicate)
    }
}

/// A storage that forwards to `base`, serves its rows through `TripwireRows`,
/// and trips on an armed ledger read for `GLKEstateFormat`.
struct TripwireStorage: Storage {
    let base: any Storage
    let log = TripwireLog()

    private func checkKit(_ kitID: String) throws { try log.check("ledger:\(kitID)", owned: kitID == GLKOwned.formatKit) }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { TripwireRows(base: base.rowStore, log: log) }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    var encryptionPending: Bool { base.encryptionPending }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func databaseHasUserTables() async throws -> Bool { try await base.databaseHasUserTables() }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
    func close() async { await base.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try checkKit(kitID)
        return try await base.currentSchemaVersion(for: kitID)
    }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try checkKit(kitID)
        return try await base.schemaLedgerVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await base.transaction(isolation: isolation, block)
    }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withBulkWrites(body)
    }
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
}

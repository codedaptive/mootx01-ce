import Foundation
import os
import PersistenceKit
@testable import LocusKit

final class BatchCounter: Sendable {
    private let value = OSAllocatedUnfairLock(initialState: 0)
    func increment() { value.withLock { $0 += 1 } }
    func reset() { value.withLock { $0 = 0 } }
    var count: Int { value.withLock { $0 } }
}

struct BatchRows: RowStore {
    let base: any RowStore
    let counter: BatchCounter
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle { try await base.insert(table: table, values: values) }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle { try await base.upsert(table: table, values: values, conflictColumns: conflictColumns) }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int { try await base.update(table: table, values: values, where: predicate) }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int { try await base.delete(table: table, where: predicate) }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle { try await base.insertSync(table: table, values: values) }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle { try await base.upsertSync(table: table, values: values, conflictColumns: conflictColumns) }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int { try await base.deleteSync(table: table, where: predicate) }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        counter.increment(); return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        counter.increment(); return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int { counter.increment(); return try await base.count(table: table, where: predicate) }
}

struct BatchStorage: Storage {
    let base: any Storage
    let counter = BatchCounter()
    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { BatchRows(base: base.rowStore, counter: counter) }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    var encryptionPending: Bool { base.encryptionPending }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
    func databaseHasUserTables() async throws -> Bool { try await base.databaseHasUserTables() }
    func close() async { await base.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot { try await base.captureInventorySnapshot(limits: limits) }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await base.currentSchemaVersion(for: kitID) }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await base.schemaLedgerVersion(for: kitID) }
    func renameSchemaKit(from: String, to: String) async throws -> SchemaKitRenameOutcome { try await base.renameSchemaKit(from: from, to: to) }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T { try await base.transaction(isolation: isolation, block) }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T { try await base.withBulkWrites(body) }
    func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T { try await base.withDeferredCheckpoints(walPages: walPages, body) }
}

struct BatchSource: FactDerivationAcceptanceSource {
    let counter = BatchCounter()
    let digests = OSAllocatedUnfairLock(initialState: [String]())
    let pointers: [String: FactDerivationAcceptancePointer]
    func carriesBindingProtocolByEstateFormat() async throws -> Bool { false }
    func acceptancePointer(workKeyDigest: String) async throws -> FactDerivationAcceptancePointer? {
        counter.increment(); digests.withLock { $0.append(workKeyDigest) }; return pointers[workKeyDigest]
    }
}

enum AcceptanceFailure: Error, Equatable {
    case rejected(String)
}

struct ThrowingAcceptanceSource: FactDerivationAcceptanceSource {
    let failingDigest: String

    func carriesBindingProtocolByEstateFormat() async throws -> Bool { false }

    func acceptancePointer(workKeyDigest: String) async throws -> FactDerivationAcceptancePointer? {
        if workKeyDigest == failingDigest { throw AcceptanceFailure.rejected(workKeyDigest) }
        return FactDerivationAcceptancePointer(resultID: "result", sourceRevisionDigest: "revision")
    }
}

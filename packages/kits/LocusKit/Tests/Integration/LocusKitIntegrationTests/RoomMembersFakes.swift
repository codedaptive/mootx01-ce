// codechi:test integration
import Foundation
import PersistenceKit
import SubstrateTypes
import Synchronization
@testable import LocusKit

struct RoomQuery: Sendable {
    let columns: [String]?
    let order: [String]
    let skipped: Int
}

final class RoomQueryLog: Sendable {
    private let entries = Mutex<[RoomQuery]>([])
    private let groupedEntries = Mutex<[String]>([])
    func recordGrouped(_ table: String) { groupedEntries.withLock { $0.append(table) } }
    var groupedCalls: [String] { groupedEntries.withLock { $0 } }
    func record(_ table: String, _ columns: [String]?, _ order: [OrderClause], skipped: Int = 0) {
        guard table == "drawers" else { return }
        entries.withLock { $0.append(RoomQuery(columns: columns, order: order.map(\.column.name), skipped: skipped)) }
    }
    func clear() {
        entries.withLock { $0.removeAll() }
        groupedEntries.withLock { $0.removeAll() }
    }
    var queries: [RoomQuery] { entries.withLock { $0 } }
}

struct RoomRecordingRows: RowStore {
    let base: any RowStore
    let log: RoomQueryLog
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
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await base.count(table: table, where: predicate)
    }
    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        log.recordGrouped(table)
        return try await base.countGrouped(table: table, groupBy: groupBy, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        log.record(table, nil, orderBy)
        return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        log.record(table, columns, orderBy)
        return try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        let (rows, skipped) = try await base.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        let healthy = rows.filter { table != "drawers" || $0["adjectiveBitmap"] != .text("invalid-bitmap") }
        let total = skipped + (rows.count - healthy.count)
        log.record(table, columns, orderBy, skipped: total)
        return (healthy, total)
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
}

struct RoomRecordingTransaction: StorageTransaction {
    let base: any StorageTransaction
    let log: RoomQueryLog
    var rowStore: any RowStore { RoomRecordingRows(base: base.rowStore, log: log) }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
}

struct RoomRecordingStorage: Storage {
    let base: any Storage
    let log: RoomQueryLog
    var configuration: EstateConfiguration { base.configuration }
    var encryptionPending: Bool { base.encryptionPending }
    var rowStore: any RowStore { RoomRecordingRows(base: base.rowStore, log: log) }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func databaseHasUserTables() async throws -> Bool { try await base.databaseHasUserTables() }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func auditTableExists() async throws -> Bool { try await base.auditTableExists() }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
    func close() async { await base.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await base.transaction(isolation: isolation) { tx in
            try await block(RoomRecordingTransaction(base: tx, log: log))
        }
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await base.currentSchemaVersion(for: kitID) }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await base.schemaLedgerVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T { try await base.withBulkWrites(body) }
    func withBulkWrites<T: Sendable>(options: BulkWriteOptions, _ body: @Sendable () async throws -> T) async throws -> T { try await base.withBulkWrites(options: options, body) }
    func withIndicesDropped<T: Sendable>(_ names: [String], _ body: @Sendable () async throws -> T) async throws -> T { try await base.withIndicesDropped(names, body) }
    func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T { try await base.withDeferredCheckpoints(walPages: walPages, body) }
    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult { try await base.checkpointWAL(mode: mode) }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot { try await base.captureInventorySnapshot(limits: limits) }
}

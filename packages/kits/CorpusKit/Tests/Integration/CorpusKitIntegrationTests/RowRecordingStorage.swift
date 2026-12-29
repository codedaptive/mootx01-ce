// Records writes through Storage, RowStore, BlobStore and AuditLog.
import Foundation
import PersistenceKit
import SubstrateTypes
import Synchronization

struct RecordedWrite: Sendable {
    let surface: String
    let operation: String
    let table: String
    let values: [String: TypedValue]
    let predicate: StoragePredicate?
}

final class RowRecordingStorage: Storage {
    let inner: any Storage
    private let recorded = Mutex<[RecordedWrite]>([])
    init(inner: any Storage) { self.inner = inner }
    var writes: [RecordedWrite] { recorded.withLock { $0 } }
    func record(_ surface: String, _ operation: String, _ table: String = "", values: [String: TypedValue] = [:], predicate: StoragePredicate? = nil) {
        recorded.withLock { $0.append(RecordedWrite(surface: surface, operation: operation, table: table, values: values, predicate: predicate)) }
    }
    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { RecordingRows(inner: inner.rowStore, owner: self) }
    var blobStore: any BlobStore { RecordingBlobs(inner: inner.blobStore, owner: self) }
    var auditLog: any AuditLog { RecordingAudit(inner: inner.auditLog, owner: self) }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
    var encryptionPending: Bool { inner.encryptionPending }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func migrate(to schema: SchemaDeclaration) async throws { record("storage", "migrate", schema.kitID); try await inner.migrate(to: schema) }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func auditTableExists() async throws -> Bool { try await inner.auditTableExists() }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await inner.transaction(isolation: isolation) { transaction in
            try await block(RecordingTransaction(inner: transaction, owner: self))
        }
    }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        record("storage", "withBulkWrites"); return try await inner.withBulkWrites(body)
    }
    func withBulkWrites<T: Sendable>(options: BulkWriteOptions, _ body: @Sendable () async throws -> T) async throws -> T {
        record("storage", "withBulkWrites"); return try await inner.withBulkWrites(options: options, body)
    }
    func withIndicesDropped<T: Sendable>(_ names: [String], _ body: @Sendable () async throws -> T) async throws -> T {
        record("storage", "withIndicesDropped", names.joined(separator: ",")); return try await inner.withIndicesDropped(names, body)
    }
    func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T { try await inner.withDeferredCheckpoints(walPages: walPages, body) }
    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult { try await inner.checkpointWAL(mode: mode) }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot { try await inner.captureInventorySnapshot(limits: limits) }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion { try await inner.schemaLedgerVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        record("storage", "renameSchemaKit", oldKitID); return try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
}

private struct RecordingTransaction: StorageTransaction {
    let inner: any StorageTransaction
    let owner: RowRecordingStorage
    var rowStore: any RowStore { RecordingRows(inner: inner.rowStore, owner: owner) }
    var blobStore: any BlobStore { RecordingBlobs(inner: inner.blobStore, owner: owner) }
    var auditLog: any AuditLog { RecordingAudit(inner: inner.auditLog, owner: owner) }
}

private struct RecordingRows: RowStore {
    let inner: any RowStore
    let owner: RowRecordingStorage
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        owner.record("row", "insert", table, values: values); return try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        owner.record("row", "upsert", table, values: values); return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        owner.record("row", "update", table, values: values, predicate: predicate); return try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        owner.record("row", "delete", table, predicate: predicate); return try await inner.delete(table: table, where: predicate)
    }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        owner.record("row", "insertSync", table, values: values); return try await inner.insertSync(table: table, values: values)
    }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        owner.record("row", "upsertSync", table, values: values); return try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        owner.record("row", "deleteSync", table, predicate: predicate); return try await inner.deleteSync(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await inner.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int { try await inner.count(table: table, where: predicate) }
    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] { try await inner.countGrouped(table: table, groupBy: groupBy, where: predicate) }
}

private struct RecordingBlobs: BlobStore {
    let inner: any BlobStore
    let owner: RowRecordingStorage
    func put(key: BlobKey, bytes: Data) async throws { owner.record("blob", "put", String(describing: key)); try await inner.put(key: key, bytes: bytes) }
    func delete(key: BlobKey) async throws { owner.record("blob", "delete", String(describing: key)); try await inner.delete(key: key) }
    func get(key: BlobKey) async throws -> Data? { try await inner.get(key: key) }
    func exists(key: BlobKey) async throws -> Bool { try await inner.exists(key: key) }
    func size(key: BlobKey) async throws -> Int? { try await inner.size(key: key) }
    func listKeys() async throws -> [BlobKey] { try await inner.listKeys() }
}

private struct RecordingAudit: AuditLog {
    let inner: any AuditLog
    let owner: RowRecordingStorage
    func append(_ event: AuditEvent) async throws {
        owner.record("audit", "append", "_storagekit_audit", values: ["event_id": .uuid(event.eventID), "hlc": .hlc(event.hlc)])
        try await inner.append(event)
    }
    func appendBatch(_ events: [AuditEvent]) async throws {
        if events.isEmpty { owner.record("audit", "appendBatch", "_storagekit_audit") }
        for event in events {
            owner.record("audit", "appendBatch", "_storagekit_audit", values: ["event_id": .uuid(event.eventID), "hlc": .hlc(event.hlc)])
        }
        try await inner.appendBatch(events)
    }
    func iterate(after: HLC?, rowID: UUID?, limit: Int) async throws -> [AuditEvent] { try await inner.iterate(after: after, rowID: rowID, limit: limit) }
    func eventsForRow(_ rowID: UUID) async throws -> [AuditEvent] { try await inner.eventsForRow(rowID) }
    func count() async throws -> Int { try await inner.count() }
}

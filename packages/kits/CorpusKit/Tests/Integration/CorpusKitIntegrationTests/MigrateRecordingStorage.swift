import PersistenceKit
import Synchronization

final class MigrateRecordingStorage: Storage {
    let inner: any Storage
    private let migrations = Mutex<[String]>([])
    private let existing = Mutex<[String]>([])

    init(inner: any Storage) { self.inner = inner }

    var migratedKitIDs: [String] { migrations.withLock { ids in ids } }
    var openedKitIDs: [String] { existing.withLock { ids in ids } }
    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
    var encryptionPending: Bool { inner.encryptionPending }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws {
        existing.withLock { ids in ids.append(schema.kitID) }
        try await inner.openExisting(schema: schema)
    }
    func migrate(to schema: SchemaDeclaration) async throws {
        migrations.withLock { ids in ids.append(schema.kitID) }
        try await inner.migrate(to: schema)
    }
    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
    func auditTableExists() async throws -> Bool { try await inner.auditTableExists() }
    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await inner.withBulkWrites(body)
    }
    func withBulkWrites<T: Sendable>(options: BulkWriteOptions, _ body: @Sendable () async throws -> T) async throws -> T {
        try await inner.withBulkWrites(options: options, body)
    }
    func withIndicesDropped<T: Sendable>(_ names: [String], _ body: @Sendable () async throws -> T) async throws -> T {
        try await inner.withIndicesDropped(names, body)
    }
    func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T {
        try await inner.withDeferredCheckpoints(walPages: walPages, body)
    }
    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        try await inner.checkpointWAL(mode: mode)
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await inner.schemaLedgerVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
}

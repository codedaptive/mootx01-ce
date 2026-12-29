import Foundation
import PersistenceKit

final class SideSchemaRecordingStorage: Storage, @unchecked Sendable {
    let base: any Storage
    let failingTableExists: Bool
    private let lock = NSLock()
    private var recorded: [String] = []
    private var migrations: [String] = []
    var migrated: [String] { lock.withLock { migrations } }

    init(base: any Storage, failingTableExists: Bool = false) {
        self.base = base
        self.failingTableExists = failingTableExists
    }

    var attached: [String] { lock.withLock { recorded } }

    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { base.rowStore }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    var encryptionPending: Bool { base.encryptionPending }
    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws {
        lock.withLock { recorded.append(schema.kitID) }
        try await base.openExisting(schema: schema)
    }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws { try await base.openExistingForUpgrade(schema: schema) }
    func databaseHasUserTables() async throws -> Bool { try await base.databaseHasUserTables() }
    func tableExists(_ name: String) async throws -> Bool {
        if failingTableExists { throw CatalogUnreachable() }
        return try await base.tableExists(name)
    }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
    func close() async { await base.close() }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await base.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws {
        lock.withLock { migrations.append(schema.kitID) }
        try await base.migrate(to: schema)
    }
    func transaction<T: Sendable>(isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await base.transaction(isolation: isolation, block)
    }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withBulkWrites(body)
    }
    func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
}

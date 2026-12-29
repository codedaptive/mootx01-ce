import PersistenceKit

public protocol ForwardingStorage: Storage {
    var base: any Storage { get }
}

public extension ForwardingStorage {
    var configuration: EstateConfiguration { base.configuration }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    var encryptionPending: Bool { base.encryptionPending }

    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await base.openExistingForUpgrade(schema: schema)
    }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func auditTableExists() async throws -> Bool { try await base.auditTableExists() }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
    func schemaLadderBase() -> SchemaLadderBase? { base.schemaLadderBase() }
    func databaseHasUserTables() async throws -> Bool { try await base.databaseHasUserTables() }
    func close() async { await base.close() }
    func transaction<T: Sendable>(
        isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await base.transaction(isolation: isolation, block)
    }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withBulkWrites(body)
    }
    func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withBulkWrites(options: options, body)
    }
    func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withIndicesDropped(names, body)
    }
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        try await base.checkpointWAL(mode: mode)
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await base.currentSchemaVersion(for: kitID)
    }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await base.schemaLedgerVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
}

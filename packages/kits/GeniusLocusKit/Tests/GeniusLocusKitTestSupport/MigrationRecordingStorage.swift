import Foundation
import PersistenceKit

public final class MigrationRecordingStorage: Storage, @unchecked Sendable {
    private let base: any Storage
    private let lock = NSLock()
    private var recorded: [String] = []

    private var deleteFaultTable: String?
    public var failingDeleteTable: String? {
        get { lock.withLock { deleteFaultTable } }
        set { lock.withLock { deleteFaultTable = newValue } }
    }
    public init(_ base: any Storage, failingDeleteTable: String? = nil) {
        self.base = base
        self.deleteFaultTable = failingDeleteTable
    }
    public var calls: [String] { lock.withLock { recorded } }
    public func reset() { lock.withLock { recorded.removeAll() } }
    func record(_ name: String) { lock.withLock { recorded.append(name) } }

    public var configuration: EstateConfiguration { record("configuration"); return base.configuration }
    public var encryptionPending: Bool { record("encryptionPending"); return base.encryptionPending }
    public var rowStore: any RowStore { record("rowStore"); return MigrationRecordingRows(base: base.rowStore, recorder: self) }
    public var blobStore: any BlobStore { record("blobStore"); return base.blobStore }
    public var auditLog: any AuditLog { record("auditLog"); return base.auditLog }
    public var observer: any StorageObserver { record("observer"); return base.observer }
    public var datasetStore: any DatasetStore { get throws { record("datasetStore"); return try base.datasetStore } }

    public func open(schema: SchemaDeclaration) async throws { record("open:\(schema.kitID)"); try await base.open(schema: schema) }
    public func openExisting(schema: SchemaDeclaration) async throws {
        record("openExisting:\(schema.kitID)"); try await base.openExisting(schema: schema)
    }
    public func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        record("openExistingForUpgrade:\(schema.kitID)"); try await base.openExistingForUpgrade(schema: schema)
    }
    public func tableExists(_ name: String) async throws -> Bool { record("tableExists:\(name)"); return try await base.tableExists(name) }
    public func auditTableExists() async throws -> Bool { record("auditTableExists"); return try await base.auditTableExists() }
    public func hasNoTables() async throws -> Bool { record("hasNoTables"); return try await base.hasNoTables() }
    public func databaseHasUserTables() async throws -> Bool { record("databaseHasUserTables"); return try await base.databaseHasUserTables() }
    public func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        record("schemaLedgerVersion:\(kitID)"); return try await base.schemaLedgerVersion(for: kitID)
    }
    public func close() async { record("close"); await base.close() }
    public func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        record("transaction"); return try await base.transaction(isolation: isolation) { transaction in
            try await block(MigrationRecordingTransaction(base: transaction, recorder: self))
        }
    }
    public func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        record("withBulkWrites"); return try await base.withBulkWrites(body)
    }
    public func withBulkWrites<T: Sendable>(options: BulkWriteOptions, _ body: @Sendable () async throws -> T) async throws -> T {
        record("withBulkWritesOptions"); return try await base.withBulkWrites(options: options, body)
    }
    public func withIndicesDropped<T: Sendable>(_ names: [String], _ body: @Sendable () async throws -> T) async throws -> T {
        record("withIndicesDropped"); return try await base.withIndicesDropped(names, body)
    }
    public func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T {
        record("withDeferredCheckpoints"); return try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
    public func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        record("checkpointWAL"); return try await base.checkpointWAL(mode: mode)
    }
    public func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        record("captureInventorySnapshot"); return try await base.captureInventorySnapshot(limits: limits)
    }
    public func currentSchemaVersion() async throws -> Int { record("currentSchemaVersion"); return try await base.currentSchemaVersion() }
    public func currentSchemaVersion(for kitID: String) async throws -> Int {
        record("currentSchemaVersion:\(kitID)"); return try await base.currentSchemaVersion(for: kitID)
    }
    public func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        record("renameSchemaKit"); return try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    public func migrate(to schema: SchemaDeclaration) async throws { record("migrate"); try await base.migrate(to: schema) }
    public func schemaLadderBase() -> SchemaLadderBase? { record("schemaLadderBase"); return base.schemaLadderBase() }
}

extension MigrationRecordingStorage: StorageMaintenance {
    public func estimatedReclaimableBytes() async throws -> Int64 {
        record("estimatedReclaimableBytes")
        guard let maintenance = base as? any StorageMaintenance else { throw StorageError.featureGated(feature: "maintenance") }
        return try await maintenance.estimatedReclaimableBytes()
    }
    public func performMaintenance(progress: (@Sendable (StorageMaintenanceProgress) -> Void)?, shouldCancel: (@Sendable () -> Bool)?) async throws -> StorageMaintenanceReport {
        record("performMaintenance")
        guard let maintenance = base as? any StorageMaintenance else { throw StorageError.featureGated(feature: "maintenance") }
        return try await maintenance.performMaintenance(progress: progress, shouldCancel: shouldCancel)
    }
    public func normalizeGeometry() async throws -> GeometryNormalizationReport {
        record("normalizeGeometry")
        guard let maintenance = base as? any StorageMaintenance else { throw StorageError.featureGated(feature: "maintenance") }
        return try await maintenance.normalizeGeometry()
    }
}

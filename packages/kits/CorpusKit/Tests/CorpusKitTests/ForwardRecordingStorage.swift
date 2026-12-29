// Records what the inbound wrapper forwards: the forwarded `Storage` members its tests check (call and arguments), with
// the bulk-write options, index-drop windows and audit-table probe count kept for direct assertion.
import Foundation
import PersistenceKit
import PersistenceKitInMemory

final class ForwardRecordingStorage: Storage, @unchecked Sendable {
    private let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    private let lock = NSLock()
    private var options: [BulkWriteOptions] = []
    private var indexNames: [[String]] = []
    private var auditCalls = 0
    private let auditAnswer: Bool
    private let checkpointAnswer: Result<WalCheckpointResult, StorageError>
    private var calls: [String] = []
    var recordedCalls: [String] { lock.withLock { calls } }

    var encryptionPending: Bool {
        lock.withLock { calls.append("encryptionPending") }
        return true
    }
    var datasetStore: any DatasetStore {
        get throws {
            lock.withLock { calls.append("datasetStore") }
            return try base.datasetStore
        }
    }
    func openExisting(schema: SchemaDeclaration) async throws {
        lock.withLock { calls.append("openExisting:\(schema.kitID):\(schema.version):\(schema.tables.count)") }
    }
    func tableExists(_ name: String) async throws -> Bool {
        lock.withLock { calls.append("tableExists:\(name)") }
        return true
    }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        lock.withLock { calls.append("schemaLedgerVersion:\(kitID)") }
        return .version(17)
    }
    func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T {
        lock.withLock { calls.append("withDeferredCheckpoints:\(walPages)") }
        return try await body()
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        lock.withLock { calls.append("captureInventorySnapshot:\(limits.maxRowsPerTable):\(limits.maxSerializedBytes)") }
        throw InventorySnapshotError.rowLimitExceeded(table: "sentinel", limit: 7)
    }

    init(
        auditTableExists: Bool = false,
        checkpointAnswer: Result<WalCheckpointResult, StorageError> = .success(
            WalCheckpointResult(busy: true, log: 11, checkpointed: 7))
    ) {
        auditAnswer = auditTableExists
        self.checkpointAnswer = checkpointAnswer
    }

    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        lock.withLock { calls.append("checkpointWAL:\(mode)") }
        return try checkpointAnswer.get()
    }

    var recordedOptions: [BulkWriteOptions] { lock.withLock { options } }
    var recordedIndexNames: [[String]] { lock.withLock { indexNames } }
    var recordedAuditCalls: Int { lock.withLock { auditCalls } }
    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { base.rowStore }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }

    func open(schema: SchemaDeclaration) async throws {
        try await base.open(schema: schema)
    }

    func close() async { await base.close() }

    func transaction<T: Sendable>(
        isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await base.transaction(isolation: isolation, block)
    }

    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        lock.withLock { calls.append("withBulkWrites") }
        return try await base.withBulkWrites(body)
    }

    func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        lock.withLock { self.options.append(options) }
        return try await base.withBulkWrites(options: options, body)
    }

    func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        lock.withLock { indexNames.append(names) }
        return try await base.withIndicesDropped(names, body)
    }

    func auditTableExists() async throws -> Bool {
        lock.withLock { auditCalls += 1 }
        return auditAnswer
    }

    func currentSchemaVersion() async throws -> Int {
        try await base.currentSchemaVersion()
    }

    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await base.currentSchemaVersion(for: kitID)
    }

    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }

    func migrate(to schema: SchemaDeclaration) async throws {
        try await base.migrate(to: schema)
    }
}

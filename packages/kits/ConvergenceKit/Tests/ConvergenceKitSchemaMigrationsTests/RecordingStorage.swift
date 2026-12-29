import Foundation
import ConvergenceKit
import ConvergenceKitFederation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite

/// A storage that forwards every requirement to `base` and records the name of each call it receives.
final class RecordingStorage: Storage, @unchecked Sendable {
    let base: any Storage
    private let lock = NSLock()
    private var recorded: [String] = []

    init(base: any Storage) { self.base = base }

    var calls: [String] { lock.withLock { recorded } }

    private func record(_ name: String) { lock.withLock { recorded.append(name) } }

    var configuration: EstateConfiguration { record("configuration"); return base.configuration }
    var rowStore: any RowStore { record("rowStore"); return base.rowStore }
    var blobStore: any BlobStore { record("blobStore"); return base.blobStore }
    var auditLog: any AuditLog { record("auditLog"); return base.auditLog }
    var observer: any StorageObserver { record("observer"); return base.observer }
    var datasetStore: any DatasetStore { get throws { record("datasetStore"); return try base.datasetStore } }
    var encryptionPending: Bool { record("encryptionPending"); return base.encryptionPending }

    func open(schema: SchemaDeclaration) async throws {
        record("open(schema:\(schema.kitID))"); try await base.open(schema: schema)
    }
    func openExisting(schema: SchemaDeclaration) async throws {
        record("openExisting(schema:\(schema.kitID))"); try await base.openExisting(schema: schema)
    }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        record("openExistingForUpgrade(schema:\(schema.kitID))"); try await base.openExistingForUpgrade(schema: schema)
    }
    func tableExists(_ name: String) async throws -> Bool { record("tableExists"); return try await base.tableExists(name) }
    func auditTableExists() async throws -> Bool { record("auditTableExists"); return try await base.auditTableExists() }
    func hasNoTables() async throws -> Bool { record("hasNoTables"); return try await base.hasNoTables() }
    func databaseHasUserTables() async throws -> Bool {
        record("databaseHasUserTables"); return try await base.databaseHasUserTables()
    }
    func close() async { record("close"); await base.close() }
    func transaction<T: Sendable>(
        isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        record("transaction"); return try await base.transaction(isolation: isolation, block)
    }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        record("withBulkWrites"); return try await base.withBulkWrites(body)
    }
    func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        record("withBulkWrites(options:)"); return try await base.withBulkWrites(options: options, body)
    }
    func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        record("withIndicesDropped"); return try await base.withIndicesDropped(names, body)
    }
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        record("withDeferredCheckpoints"); return try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        record("checkpointWAL"); return try await base.checkpointWAL(mode: mode)
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        record("captureInventorySnapshot"); return try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int {
        record("currentSchemaVersion()"); return try await base.currentSchemaVersion()
    }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        record("currentSchemaVersion(for:\(kitID))"); return try await base.currentSchemaVersion(for: kitID)
    }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        record("schemaLedgerVersion(for:\(kitID))"); return try await base.schemaLedgerVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        record("renameSchemaKit"); return try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws {
        record("migrate(to:\(schema.kitID))"); try await base.migrate(to: schema)
    }
    func schemaLadderBase() -> SchemaLadderBase? { base.schemaLadderBase() }
}

let appSchema = SchemaDeclaration(
    kitID: "TestApp", version: 1,
    tables: [TableDeclaration(name: "items", columns: [.uuid("id"), .text("title")], primaryKey: ["id"])]
)

enum StoreKind: String, CaseIterable, Sendable {
    case sqlite, inMemory

    func open(in directory: URL) async throws -> any Storage {
        let estateID = UUID()
        let storage: any Storage = switch self {
        case .sqlite:
            try SQLiteStorage(configuration: EstateConfiguration(
                estateID: estateID, backend: .sqlite(url: directory.appendingPathComponent("estate.sqlite"),
                                                     busyTimeout: 5.0)))
        case .inMemory:
            InMemoryStorage(configuration: EstateConfiguration(estateID: estateID, backend: .inMemory))
        }
        try await storage.open(schema: appSchema)
        return storage
    }
}

func plantOlderSideSchemas(_ storage: any Storage) async throws {
    let ck = CKSideSchema.declaration
    try await storage.migrate(to: SchemaDeclaration(
        kitID: ck.kitID, version: 10, tables: ck.tables.filter { $0.name != "_ck_outbound_fence" }))
    let fed = FederationStateActor.fedSyncSchemaDeclaration
    try await storage.migrate(to: SchemaDeclaration(
        kitID: fed.kitID, version: 7, tables: fed.tables.filter { $0.name != "_fed_outbound_fence" }))
    _ = try await storage.rowStore.insert(table: "_ck_outbox", values: [
        "id": .uuid(UUID()), "table_name": .text("items"), "row_key": .text(UUID().uuidString),
        "event": .text("delete"), "enqueued_at": .text("2026-01-01T00:00:00Z"),
    ])
    _ = try await storage.rowStore.insert(table: "_fed_outbox", values: [
        "id": .uuid(UUID()), "table_name": .text("items"), "row_key": .text(UUID().uuidString),
        "payload": .blob(Data([1])), "enqueued_at": .text("2026-01-01T00:00:00Z"),
    ])
}

func withScratchDirectory<T>(_ body: (URL) async throws -> T) async throws -> T {
    let directory = FileManager.default.temporaryDirectory
        .appendingPathComponent("cvk-upgrade-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
    defer { try? FileManager.default.removeItem(at: directory) }
    return try await body(directory)
}

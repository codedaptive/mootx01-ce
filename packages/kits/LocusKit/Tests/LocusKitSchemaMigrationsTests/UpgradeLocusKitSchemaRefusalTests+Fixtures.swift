import Foundation
import LocusKitSchemaMigrations
import PersistenceKit
import PersistenceKitInMemory

extension UpgradeLocusKitSchemaRefusalTests {
    enum Outcome: Equatable, Sendable {
        case notAdmitted
        case notSupported(String)
        case featureGated(String)
        case report(Int)
    }

    struct UpgradeCase: Sendable {
        let stored: Int
        let empty: Bool
        let admitted: Bool
        let target: Int
        let outcome: Outcome
        let calls: [String]
        var backend: BackendConfiguration = .inMemory
        var hasLadderBase = true
    }

    struct Resolver: KGFactForeignKeyResolver {
        func lineageID(forStableSourceKey: String) -> UUID { UUID() }
    }

    final class ScriptedStorage: Storage, @unchecked Sendable {
        private let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        private let lock = NSLock()
        private var recorded: [String] = []
        let version: Int
        let empty: Bool

        private let backend: BackendConfiguration
        private let hasLadderBase: Bool

        init(version: Int, empty: Bool, backend: BackendConfiguration = .inMemory, hasLadderBase: Bool = true) {
            self.backend = backend
            self.hasLadderBase = hasLadderBase
            self.version = version
            self.empty = empty
        }

        var calls: [String] { lock.lock(); defer { lock.unlock() }; return recorded }
        private func note(_ call: String) { lock.lock(); recorded.append(call); lock.unlock() }
        var configuration: EstateConfiguration {
            note("configuration")
            return EstateConfiguration(estateID: base.configuration.estateID, backend: backend)
        }
        var rowStore: any RowStore { note("rowStore"); return base.rowStore }
        var blobStore: any BlobStore { note("blobStore"); return base.blobStore }
        var auditLog: any AuditLog { note("auditLog"); return base.auditLog }
        var observer: any StorageObserver { note("observer"); return base.observer }
        var datasetStore: any DatasetStore { get throws { note("datasetStore"); return try base.datasetStore } }
        var encryptionPending: Bool { note("encryptionPending"); return false }
        func currentSchemaVersion() async throws -> Int { note("currentSchemaVersion"); return version }
        func currentSchemaVersion(for kitID: String) async throws -> Int {
            note("currentSchemaVersion \(kitID)"); return version
        }
        func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
            note("schemaLedgerVersion \(kitID)"); return .version(version)
        }
        func hasNoTables() async throws -> Bool { note("hasNoTables"); return empty }
        func tableExists(_ name: String) async throws -> Bool { note("tableExists \(name)"); return false }
        func auditTableExists() async throws -> Bool { note("auditTableExists"); return false }
        func databaseHasUserTables() async throws -> Bool { note("databaseHasUserTables"); return !empty }
        func open(schema: SchemaDeclaration) async throws { note("open") }
        func openExisting(schema: SchemaDeclaration) async throws { note("openExisting") }
        func openExistingForUpgrade(schema: SchemaDeclaration) async throws { note("openExistingForUpgrade") }
        func migrate(to schema: SchemaDeclaration) async throws { note("migrate") }
        func schemaLadderBase() -> SchemaLadderBase? {
            note("schemaLadderBase")
            return hasLadderBase ? base.schemaLadderBase() : nil
        }
        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
            note("renameSchemaKit")
            throw StorageError.featureGated(feature: "scripted rename")
        }
        func close() async { note("close") }
        func transaction<T: Sendable>(isolation: IsolationLevel,
            _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
            note("transaction")
            throw StorageError.featureGated(feature: "scripted transaction")
        }
        func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
            note("captureInventorySnapshot")
            throw StorageError.featureGated(feature: "scripted snapshot")
        }
        func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
            note("withBulkWrites"); return try await body()
        }
        func withBulkWrites<T: Sendable>(options: BulkWriteOptions,
            _ body: @Sendable () async throws -> T) async throws -> T {
            note("withBulkWrites options"); return try await body()
        }
        func withDeferredCheckpoints<T: Sendable>(walPages: Int,
            _ body: @Sendable () async throws -> T) async throws -> T {
            note("withDeferredCheckpoints"); return try await body()
        }
        func withIndicesDropped<T: Sendable>(_ names: [String],
            _ body: @Sendable () async throws -> T) async throws -> T {
            note("withIndicesDropped"); return try await body()
        }
        func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
            note("checkpointWAL"); return .noWAL
        }
    }
}

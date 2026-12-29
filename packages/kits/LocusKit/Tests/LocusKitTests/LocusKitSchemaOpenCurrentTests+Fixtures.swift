import Foundation
import PersistenceKit
import PersistenceKitInMemory
@testable import LocusKit

extension LocusKitSchemaOpenCurrentTests {
    final class ScriptedStorage: Storage, @unchecked Sendable {
        let base = StorageWrapperForwardingTests.RecordingStorage(base: InMemoryStorage(
            configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
        let version: Int
        let empty: Bool
        private let lock = NSLock()
        private var recorded: [String] = []

        init(version: Int, empty: Bool = false) {
            self.version = version
            self.empty = empty
        }

        var calls: [String] { lock.lock(); defer { lock.unlock() }; return recorded }
        private func note(_ value: String) { lock.lock(); recorded.append(value); lock.unlock() }
        var configuration: EstateConfiguration { base.configuration }
        var rowStore: any RowStore { note("rowStore"); return base.rowStore }
        var blobStore: any BlobStore { note("blobStore"); return base.blobStore }
        var auditLog: any AuditLog { note("auditLog"); return base.auditLog }
        var observer: any StorageObserver { note("observer"); return base.observer }
        func currentSchemaVersion() async throws -> Int { note("version"); return version }
        func currentSchemaVersion(for kitID: String) async throws -> Int {
            note("version \(kitID)"); return version
        }
        func hasNoTables() async throws -> Bool { note("hasNoTables"); return empty }
        func open(schema: SchemaDeclaration) async throws {
            note("open \(schema.kitID) \(schema.version) \(schema.migrations.count)")
        }
        func openExisting(schema: SchemaDeclaration) async throws {
            note("openExisting \(schema.kitID) \(schema.version) \(schema.migrations.count)")
        }
        func migrate(to schema: SchemaDeclaration) async throws { note("migrate") }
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
    }
}

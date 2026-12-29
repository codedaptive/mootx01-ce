import PersistenceKit
import Synchronization

final class LateBusyStorage: Storage {
    let inner: any Storage
    let control: LateBusyControl

    init(inner: any Storage, control: LateBusyControl) {
        self.inner = inner
        self.control = control
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { inner.rowStore }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }

    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await inner.transaction(isolation: isolation) { transaction in
            let tables = LateWriteTables()
            let result = try await block(LateWriteTransaction(inner: transaction, tables: tables))
            if let target = self.control.target.withLock({ $0 }),
               tables.value.withLock({ $0.contains(target) }) {
                self.control.failures.withLock { $0 += 1 }
                self.control.changes.continuation.yield(())
                throw StorageError.backendError(underlying: "database is locked")
            }
            return result
        }
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}

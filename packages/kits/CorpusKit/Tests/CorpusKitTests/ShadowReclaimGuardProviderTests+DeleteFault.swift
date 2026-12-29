import PersistenceKit
import PersistenceKitTestSupport

extension ShadowReclaimGuardProviderTests {
    /// Forwards storage operations while the row store can refuse a named delete.
    struct DeleteFaultStorage: Storage {
        let base: any Storage
        let cell: FaultCell

        var configuration: EstateConfiguration { base.configuration }
        var rowStore: any RowStore { DeleteFaultRows(base: base.rowStore, cell: cell) }
        var blobStore: any BlobStore { base.blobStore }
        var auditLog: any AuditLog { base.auditLog }
        var observer: any StorageObserver { base.observer }
        var encryptionPending: Bool { base.encryptionPending }
        var datasetStore: any DatasetStore { get throws { try base.datasetStore } }

        func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
        func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
        func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
        func close() async { await base.close() }
        func transaction<T: Sendable>(
            isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T
        ) async throws -> T {
            try await base.transaction(isolation: isolation, block)
        }
        func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
            try await base.withBulkWrites(body)
        }
        func withDeferredCheckpoints<T: Sendable>(
            walPages: Int, _ body: @Sendable () async throws -> T
        ) async throws -> T {
            try await base.withDeferredCheckpoints(walPages: walPages, body)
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

    struct DeleteFaultRows: RowStore {
        let base: any RowStore
        let cell: FaultCell

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try await base.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try await base.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try await base.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            if let error = cell.tryFire(table: table) { throw error }
            return try await base.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                   limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try await base.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try await base.count(table: table, where: predicate)
        }
    }
}

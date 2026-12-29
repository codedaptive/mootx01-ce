import PersistenceKit

struct FailingIdentityStorage: Storage {
    let base: any Storage
    var configuration: EstateConfiguration { base.configuration }
    var rowStore: any RowStore { base.rowStore }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }
    var observer: any StorageObserver { base.observer }
    var datasetStore: any DatasetStore { get throws { try base.datasetStore } }
    var encryptionPending: Bool { base.encryptionPending }

    func transaction<T: Sendable>(isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
        try await base.transaction(isolation: isolation) { txn in
            try await block(FailingTransaction(base: txn))
        }
    }

    func open(schema: SchemaDeclaration) async throws { try await base.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await base.openExisting(schema: schema) }
    func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await base.openExistingForUpgrade(schema: schema)
    }
    func tableExists(_ name: String) async throws -> Bool { try await base.tableExists(name) }
    func auditTableExists() async throws -> Bool { try await base.auditTableExists() }
    func hasNoTables() async throws -> Bool { try await base.hasNoTables() }
    func databaseHasUserTables() async throws -> Bool { try await base.databaseHasUserTables() }
    func close() async { await base.close() }
    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withBulkWrites(body)
    }
    func withBulkWrites<T: Sendable>(options: BulkWriteOptions,
        _ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withBulkWrites(options: options, body)
    }
    func withIndicesDropped<T: Sendable>(_ names: [String], _ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withIndicesDropped(names, body)
    }
    func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T {
        try await base.withDeferredCheckpoints(walPages: walPages, body)
    }
    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        try await base.checkpointWAL(mode: mode)
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await base.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await base.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int { try await base.currentSchemaVersion(for: kitID) }
    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await base.schemaLedgerVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await base.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await base.migrate(to: schema) }
    func schemaLadderBase() -> SchemaLadderBase? { base.schemaLadderBase() }
}

private struct FailingTransaction: StorageTransaction, RowStore {
    let base: any StorageTransaction
    var rowStore: any RowStore { self }
    var blobStore: any BlobStore { base.blobStore }
    var auditLog: any AuditLog { base.auditLog }

    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        if table == "kg_facts" { throw IdentityUpdateFailure() }
        return try await base.rowStore.update(table: table, values: values, where: predicate)
    }
    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.rowStore.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.rowStore.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.rowStore.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?) async throws -> [StorageRow] {
        try await base.rowStore.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        try await base.rowStore.query(table: table, where: predicate, orderBy: orderBy,
            limit: limit, offset: offset, columns: columns)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await base.rowStore.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
            limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await base.rowStore.count(table: table, where: predicate)
    }
    func countGrouped(table: String, groupBy: GroupKey, where predicate: StoragePredicate?) async throws -> [RowGroupCount] {
        try await base.rowStore.countGrouped(table: table, groupBy: groupBy, where: predicate)
    }
    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await base.rowStore.insertSync(table: table, values: values)
    }
    func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await base.rowStore.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await base.rowStore.deleteSync(table: table, where: predicate)
    }
}

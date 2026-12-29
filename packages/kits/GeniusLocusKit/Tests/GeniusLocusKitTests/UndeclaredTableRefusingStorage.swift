import Foundation
import PersistenceKit
import PersistenceKitTestSupport

/// The tables declared on one decorated instance, and the refusals it made.
final class DeclaredTableLedger: @unchecked Sendable {
    private let lock = NSLock()
    private var declared: Set<String> = []
    private var refusedTables: [String] = []

    /// Record every table `schema` declares. Called only after the inner
    /// storage accepted the declaration.
    func declare(_ schema: SchemaDeclaration) {
        lock.lock()
        defer { lock.unlock() }
        for table in schema.tables { declared.insert(table.name) }
    }

    /// The refusal for a row operation on `table`, or nil when it is declared.
    func refusal(for table: String) -> StorageError? {
        lock.lock()
        defer { lock.unlock() }
        guard !declared.contains(table) else { return nil }
        refusedTables.append(table)
        return StorageError.invalidQuery(detail: "undeclared table: \(table)")
    }

    /// Every table a row operation was refused on, in order.
    var refused: [String] {
        lock.lock()
        defer { lock.unlock() }
        return refusedTables
    }

    /// Whether `table` is declared on the instance.
    func isDeclared(_ table: String) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        return declared.contains(table)
    }
}

/// A forwarding `RowStore` that refuses every operation on an undeclared table.
private final class RefusingRowStore: RowStore, @unchecked Sendable {
    private let inner: any RowStore
    private let ledger: DeclaredTableLedger

    init(wrapping inner: any RowStore, ledger: DeclaredTableLedger) {
        self.inner = inner
        self.ledger = ledger
    }

    private func check(_ table: String) throws {
        if let refusal = ledger.refusal(for: table) { throw refusal }
    }

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try check(table)
        return try await inner.insert(table: table, values: values)
    }

    func upsert(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try check(table)
        return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func update(
        table: String, values: [String: TypedValue], where predicate: StoragePredicate
    ) async throws -> Int {
        try check(table)
        return try await inner.update(table: table, values: values, where: predicate)
    }

    @discardableResult
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try check(table)
        return try await inner.delete(table: table, where: predicate)
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?
    ) async throws -> [StorageRow] {
        try check(table)
        return try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }

    func query(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> [StorageRow] {
        try check(table)
        return try await inner.query(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }

    func querySkipCorrupt(
        table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
        limit: Int?, offset: Int?, columns: [String]?
    ) async throws -> (rows: [StorageRow], skipped: Int) {
        try check(table)
        return try await inner.querySkipCorrupt(
            table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset,
            columns: columns)
    }

    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try check(table)
        return try await inner.count(table: table, where: predicate)
    }

    func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try check(table)
        return try await inner.insertSync(table: table, values: values)
    }

    func upsertSync(
        table: String, values: [String: TypedValue], conflictColumns: [String]
    ) async throws -> RowHandle {
        try check(table)
        return try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
    }

    @discardableResult
    func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
        try check(table)
        return try await inner.deleteSync(table: table, where: predicate)
    }
}

final class UndeclaredTableRefusingStorage: Storage, @unchecked Sendable {
    private let inner: any Storage
    private let ladderDeclares: [SchemaDeclaration]
    let ledger = DeclaredTableLedger()

    /// Wrap `inner`, an instance on which nothing has been declared yet.
    /// `migrateSchema` runs on the base storage, past this wrapper, so the
    /// declarations a test expects it to register are given as `ladderDeclares`.
    init(wrapping inner: any Storage, ladderDeclares: [SchemaDeclaration] = []) {
        self.inner = inner
        self.ladderDeclares = ladderDeclares
    }

    var configuration: EstateConfiguration { inner.configuration }
    var encryptionPending: Bool { inner.encryptionPending }
    var rowStore: any RowStore { RefusingRowStore(wrapping: inner.rowStore, ledger: ledger) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }

    func open(schema: SchemaDeclaration) async throws {
        try await inner.open(schema: schema)
        ledger.declare(schema)
    }

    func openExisting(schema: SchemaDeclaration) async throws {
        try await inner.openExisting(schema: schema)
        ledger.declare(schema)
    }

    func openExistingForUpgrade(schema: SchemaDeclaration) async throws {
        try await inner.openExistingForUpgrade(schema: schema)
        ledger.declare(schema)
    }

    func migrate(to schema: SchemaDeclaration) async throws {
        try await inner.migrate(to: schema)
        ledger.declare(schema)
    }

    func schemaLadderBase() -> SchemaLadderBase? {
        for schema in ladderDeclares { ledger.declare(schema) }
        return inner.schemaLadderBase()
    }

    func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }

    func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
        try await inner.schemaLedgerVersion(for: kitID)
    }

    func hasNoTables() async throws -> Bool { try await inner.hasNoTables() }

    func close() async { await inner.close() }

    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation) { [ledger] txn in
            try await block(DecoratedTransaction(
                rowStore: RefusingRowStore(wrapping: txn.rowStore, ledger: ledger), base: txn))
        }
    }

    func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
        try await inner.withBulkWrites(body)
    }

    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await inner.withDeferredCheckpoints(walPages: walPages, body)
    }

    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }

    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }

    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }

    func renameSchemaKit(
        from oldKitID: String, to newKitID: String
    ) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
}

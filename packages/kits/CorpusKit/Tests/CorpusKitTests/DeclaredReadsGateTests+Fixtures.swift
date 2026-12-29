// DeclaredReadsGateTests fixtures shared by the split files of the suite declared in DeclaredReadsGateTests.swift.
// Past 150 lines: the setup for DeclaredReadsGateTests's tests; one file keeps the helpers its tests share.

import CorpusKitTestSupport
import Foundation
import Testing
@testable import CorpusKit
import CorpusKitProviders
import PersistenceKit
import PersistenceKitSQLite
import QueueKit
import SQLite3
import Synchronization

extension DeclaredReadsGateTests {
    // MARK: - Refusing storage
    /// The error the refusing wrapper throws for a row operation on an undeclared table.
    struct UndeclaredTableAccess: Error, CustomStringConvertible {
        let table: String
        let operation: String
        var description: String {
            "row \(operation) on table '\(table)', which no declaration registered on this instance names"
        }
    }

    /// The table names registered through one wrapper instance.
    final class DeclaredTables: Sendable {
        private let names = Mutex<Set<String>>([])

        func register(_ schema: SchemaDeclaration) {
            names.withLock { $0.formUnion(schema.tables.map(\.name)) }
        }

        func check(_ table: String, _ operation: String) throws {
            guard names.withLock({ $0.contains(table) }) else {
                throw UndeclaredTableAccess(table: table, operation: operation)
            }
        }
    }

    /// A row store that forwards to `inner` only for tables in `declared`.
    struct DeclaringOnlyRowStore: RowStore {
        let inner: any RowStore
        let declared: DeclaredTables

        func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try declared.check(table, "insert")
            return try await inner.insert(table: table, values: values)
        }
        func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try declared.check(table, "upsert")
            return try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
        }
        func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
            try declared.check(table, "update")
            return try await inner.update(table: table, values: values, where: predicate)
        }
        func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
            try declared.check(table, "delete")
            return try await inner.delete(table: table, where: predicate)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?) async throws -> [StorageRow] {
            try declared.check(table, "query")
            return try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
        }
        func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
            try declared.check(table, "query")
            return try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }
        func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
            try declared.check(table, "count")
            return try await inner.count(table: table, where: predicate)
        }
        func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause], limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
            try declared.check(table, "query")
            return try await inner.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset, columns: columns)
        }
        func insertSync(table: String, values: [String: TypedValue]) async throws -> RowHandle {
            try declared.check(table, "insert")
            return try await inner.insertSync(table: table, values: values)
        }
        func upsertSync(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
            try declared.check(table, "upsert")
            return try await inner.upsertSync(table: table, values: values, conflictColumns: conflictColumns)
        }
        func deleteSync(table: String, where predicate: StoragePredicate) async throws -> Int {
            try declared.check(table, "delete")
            return try await inner.deleteSync(table: table, where: predicate)
        }
    }

    /// A transaction whose row store refuses undeclared tables like the store-level one.
    struct DeclaringOnlyTransaction: StorageTransaction {
        let inner: any StorageTransaction
        let declared: DeclaredTables
        var rowStore: any RowStore { DeclaringOnlyRowStore(inner: inner.rowStore, declared: declared) }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
    }

    /// Forwards everything to a real SQLite storage. Records the tables of every
    /// declaration registered through its own `open`, `migrate` and `openExisting`, and
    /// refuses any row operation (store-level or inside a transaction) on any other table.
    /// A class, not a struct: `CorpusVectorStoreLookup` refuses a non-class storage, and the
    /// shared VectorStore is keyed on this wrapper's instance.
    final class DeclaringOnlyStorage: Storage {
        let inner: SQLiteStorage
        let declared = DeclaredTables()

        init(inner: SQLiteStorage) { self.inner = inner }

        var configuration: EstateConfiguration { inner.configuration }
        var rowStore: any RowStore { DeclaringOnlyRowStore(inner: inner.rowStore, declared: declared) }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
        var observer: any StorageObserver { inner.observer }
        var datasetStore: any DatasetStore { get throws { inner.datasetStore } }
        func open(schema: SchemaDeclaration) async throws {
            try await inner.open(schema: schema)
            declared.register(schema)
        }
        func openExisting(schema: SchemaDeclaration) async throws {
            try await inner.openExisting(schema: schema)
            declared.register(schema)
        }
        func migrate(to schema: SchemaDeclaration) async throws {
            try await inner.migrate(to: schema)
            declared.register(schema)
        }
        func tableExists(_ name: String) async throws -> Bool { try await inner.tableExists(name) }
        func close() async { await inner.close() }
        func transaction<T: Sendable>(isolation: IsolationLevel, _ block: @Sendable (any StorageTransaction) async throws -> T) async throws -> T {
            let declared = declared
            return try await inner.transaction(isolation: isolation) { transaction in
                try await block(DeclaringOnlyTransaction(inner: transaction, declared: declared))
            }
        }
        func withBulkWrites<T: Sendable>(_ body: @Sendable () async throws -> T) async throws -> T {
            try await inner.withBulkWrites(body)
        }
        func withDeferredCheckpoints<T: Sendable>(walPages: Int, _ body: @Sendable () async throws -> T) async throws -> T {
            try await inner.withDeferredCheckpoints(walPages: walPages, body)
        }
        func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
            try await inner.captureInventorySnapshot(limits: limits)
        }
        func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
        func currentSchemaVersion(for kitID: String) async throws -> Int { try await inner.currentSchemaVersion(for: kitID) }
        func schemaLedgerVersion(for kitID: String) async throws -> SchemaLedgerVersion {
            try await inner.schemaLedgerVersion(for: kitID)
        }
        func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
            try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
        }
    }

    // MARK: - Fixtures
    /// A new SQLite storage instance over `url`. Each call is a separate instance, so a
    /// declaration registered on one is not registered on the next.
    static func sqliteInstance(_ url: URL) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
    }

    /// A scratch database path inside the test case's scratch directory.
    static func scratchURL(_ prefix: String) -> URL {
        TestScratch.directory.appendingPathComponent("\(prefix)-\(UUID().uuidString).sqlite3")
    }

    /// The four-record attached source the C2 pins index.
    func attachedSource() -> FixedSource {
        FixedSource([
            "doc-a": "harbour lantern tide anchor rope",
            "doc-b": "lantern meadow orchard blossom",
            "doc-c": "anchor harbour gull pier",
            "doc-d": "orchard apple cider press",
        ])
    }

    /// Migrates and indexes an attached estate at `url` on its own writable instance,
    /// closes that instance, and returns the content IDs it recalls for `query`.
    func indexAttachedEstate(
        _ url: URL, source: FixedSource, configuration: CorpusContentConfiguration, query: String
    ) async throws -> [CorpusContentID] {
        let writableStorage = try await runBlockingTestWork { try Self.sqliteInstance(url) }
        let writable = try await CorpusContentEngine(
            storage: writableStorage, configuration: configuration, source: source,
            models: [.deterministic])
        for id in try await source.activeContentIDs() {
            _ = try await writable.indexContent(id: id, now: now)
        }
        let recalled = try await writable.recall(query, limit: 10, now: now).map(\.id)
        await writableStorage.close()
        return recalled
    }

    /// A failure while editing the estate file directly, with the SQLite message.
    struct RawSQLFailure: Error, CustomStringConvertible {
        let detail: String
        var description: String { detail }
    }

    /// Runs one write statement against the estate file on a raw read-write handle and
    /// returns the number of rows it changed. Raw access is needed because the schema
    /// ledger `_storagekit_migrations` is reserved to PersistenceKit and has no row API.
    func rawExecute(_ url: URL, _ sql: String) throws -> Int32 {
        var db: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE, nil)
        // sqlite3_close accepts nil, so the handle is closed even when the open failed.
        defer { sqlite3_close(db) }
        guard rc == SQLITE_OK, let handle = db else {
            throw RawSQLFailure(detail: "sqlite3_open_v2 returned \(rc)")
        }
        guard sqlite3_exec(handle, sql, nil, nil, nil) == SQLITE_OK else {
            throw RawSQLFailure(detail: String(cString: sqlite3_errmsg(handle)))
        }
        return sqlite3_changes(handle)
    }

    /// An attached-mode source over a fixed set of records.
    actor FixedSource: CorpusContentSource {
        private let records: [String: CorpusContentRecord]
        init(_ texts: [String: String]) {
            var records: [String: CorpusContentRecord] = [:]
            for (id, text) in texts {
                records[id] = CorpusContentRecord(
                    id: id, revision: 1, digest: CorpusContentDigest.digest(text), text: text,
                    filedAt: Date(timeIntervalSince1970: 1_000))
            }
            self.records = records
        }
        func record(for id: CorpusContentID) async throws -> CorpusContentRecord? { records[id] }
        func activeContentIDs() async throws -> [CorpusContentID] { records.keys.sorted() }
        func changes(since cursor: String?, limit: Int) async throws -> CorpusContentChangeBatch { .empty }
    }

    /// A queue backend whose pending counts always fail. Writes succeed, so the latch
    /// reaches both of its count reads.
    actor FailCountBackend: QueueBackend {
        struct CountRefused: Error, Equatable {}
        func write(_ job: Job) async throws {}
        func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] { [] }
        func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] { [] }
        func pendingCount() async throws -> Int { throw CountRefused() }
        func pendingCount(stream: StreamID) async throws -> Int { throw CountRefused() }
        func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws {}
        func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws {}
        func inFlight() async throws -> [Job] { [] }
        func completed(streamID: StreamID?) async throws -> [Job] { [] }
    }

    /// Records the marker and refuses the second stream count.
    actor ReadBackFailingBackend: QueueBackend {
        struct CountRefused: Error, Equatable {}
        private(set) var calls = 0
        private(set) var jobs: [Job] = []
        func write(_ job: Job) async throws { jobs.append(job) }
        func drainAvailable(limit: Int) async throws -> [(job: Job, sessionID: SessionID)] { [] }
        func drainAvailable(stream: StreamID, limit: Int) async throws -> [(job: Job, sessionID: SessionID)] { [] }
        func pendingCount() async throws -> Int { jobs.count }
        func pendingCount(stream: StreamID) async throws -> Int {
            calls += 1
            if calls == 2 { throw CountRefused() }
            return jobs.filter { $0.streamID == stream }.count
        }
        func watch(handler: @escaping @Sendable (Job, SessionID) async throws -> Void) async throws {}
        func complete(_ jobID: JobID, status: ObservationStatus, artifacts: [ArtifactRef]) async throws {}
        func inFlight() async throws -> [Job] { [] }
        func completed(streamID: StreamID?) async throws -> [Job] { [] }
    }

    /// A small admitted cohort whose rebuild gives "anchor" the neighbour "apple".
    func cohort() -> [WingLexiconDocument] {
        [("source-a", "anchor apple bright"), ("source-b", "anchor apple calm"),
         ("source-c", "anchor apple clear")].map { id, text in
            WingLexiconDocument(id: id, revision: 1,
                digest: String(repeating: String((id.utf8.last ?? 97) % 16, radix: 16), count: 64),
                text: text, rawState: 0, rawSensitivity: 0)
        }
    }

    /// Migrates counts, basis and the payload table on one instance of `url`, rebuilds
    /// the wing there, and returns the neighbours that instance reads for "anchor".
    func enrolledEstate(_ url: URL) async throws -> WingLexiconRead {
        let storage = try Self.sqliteInstance(url)
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        try await storage.migrate(to: BasisStore.schemaDeclaration)
        try await storage.migrate(to: WingLexiconStore.payloadSchemaDeclaration)
        let store = WingLexiconStore(storage: storage)
        let report = try await store.rebuild(wingID: wingID, membershipRevision: "membership-1",
            cohort: cohort(), now: now, stillCurrent: { true })
        #expect(report.completed)
        let read = try await store.neighbours(wingID: wingID, term: "anchor")
        await storage.close()
        return read
    }
}

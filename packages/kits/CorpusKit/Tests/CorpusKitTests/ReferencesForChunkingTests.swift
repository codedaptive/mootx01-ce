// `CorpusProviderCountsStore.referencesFor` over lists larger than SQLite
// binds in one statement. A drain batch can hand it more content ids than one
// `content_id IN (...)` statement may bind (32,766 variables), which fails with
// "too many SQL variables". The InMemory backend has no such ceiling, so these
// tests run on file-backed SQLite.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import CorpusKit
import CorpusKitTestSupport

private let referencesTable = "corpus_provider_count_references"

// MARK: - Statement trace

/// The `content_id IN (...)` statements the lookup sends to the row store, in
/// the order sent, each as its list of bound ids. The result map cannot show
/// this: it is keyed by content id, so a repeated id returns one entry however
/// many statements carried it. The statements are the only place a repeat that
/// survives de-duplication is visible.
private final class InListTrace: @unchecked Sendable {
    private let lock = NSLock()
    private var statements: [[String]] = []

    func record(table: String, predicate: StoragePredicate?) {
        guard table == referencesTable, let predicate else { return }
        var found: [[String]] = []
        Self.collectContentIDLists(predicate, into: &found)
        lock.lock(); defer { lock.unlock() }
        statements += found
    }

    var recorded: [[String]] { lock.lock(); defer { lock.unlock() }; return statements }

    /// Walks the predicate the lookup builds (`and([generation, in(content_id, chunk)])`)
    /// and collects the bound ids of every `content_id IN` list.
    private static func collectContentIDLists(
        _ predicate: StoragePredicate, into found: inout [[String]]
    ) {
        switch predicate {
        case .and(let parts), .or(let parts):
            for part in parts { collectContentIDLists(part, into: &found) }
        case .not(let inner):
            collectContentIDLists(inner, into: &found)
        case .`in`(let column, let values)
            where column.table == referencesTable && column.name == "content_id":
            found.append(values.map { (value: TypedValue) -> String in
                guard case let .text(id) = value else {
                    preconditionFailure("content_id bound as \(value)")
                }
                return id
            })
        default:
            break
        }
    }
}

// MARK: - Interception

/// Forwards every call to the real row store. Each `query` with a predicate is
/// recorded in the trace before it is forwarded unchanged, so the store behaves
/// exactly as in production and only the statements are observed.
private struct TracingRowStore: RowStore {
    let inner: any RowStore
    let trace: InListTrace

    func insert(table: String, values: [String: TypedValue]) async throws -> RowHandle {
        try await inner.insert(table: table, values: values)
    }
    func upsert(table: String, values: [String: TypedValue], conflictColumns: [String]) async throws -> RowHandle {
        try await inner.upsert(table: table, values: values, conflictColumns: conflictColumns)
    }
    func update(table: String, values: [String: TypedValue], where predicate: StoragePredicate) async throws -> Int {
        try await inner.update(table: table, values: values, where: predicate)
    }
    func delete(table: String, where predicate: StoragePredicate) async throws -> Int {
        try await inner.delete(table: table, where: predicate)
    }
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?) async throws -> [StorageRow] {
        trace.record(table: table, predicate: predicate)
        return try await inner.query(table: table, where: predicate, orderBy: orderBy, limit: limit, offset: offset)
    }
    // `queryIn` (the path `referencesFor` takes) calls this six-argument form
    // with `columns` nil, so the trace must sit here as well.
    func query(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
               limit: Int?, offset: Int?, columns: [String]?) async throws -> [StorageRow] {
        trace.record(table: table, predicate: predicate)
        return try await inner.query(table: table, where: predicate, orderBy: orderBy,
                                     limit: limit, offset: offset, columns: columns)
    }
    func count(table: String, where predicate: StoragePredicate?) async throws -> Int {
        try await inner.count(table: table, where: predicate)
    }
    func querySkipCorrupt(table: String, where predicate: StoragePredicate?, orderBy: [OrderClause],
                          limit: Int?, offset: Int?, columns: [String]?) async throws -> (rows: [StorageRow], skipped: Int) {
        try await inner.querySkipCorrupt(table: table, where: predicate, orderBy: orderBy,
                                         limit: limit, offset: offset, columns: columns)
    }
}

/// Hands out a `TracingRowStore` as its row store and forwards every other call
/// to the storage it wraps. A class so that one instance, and its trace, is
/// shared by every row store it hands out.
private final class TracingStorage: Storage {
    let inner: any Storage
    let trace: InListTrace

    init(inner: any Storage, trace: InListTrace) {
        self.inner = inner
        self.trace = trace
    }

    var configuration: EstateConfiguration { inner.configuration }
    var rowStore: any RowStore { TracingRowStore(inner: inner.rowStore, trace: trace) }
    var blobStore: any BlobStore { inner.blobStore }
    var auditLog: any AuditLog { inner.auditLog }
    var observer: any StorageObserver { inner.observer }
    var datasetStore: any DatasetStore { get throws { try inner.datasetStore } }
    func open(schema: SchemaDeclaration) async throws { try await inner.open(schema: schema) }
    func openExisting(schema: SchemaDeclaration) async throws { try await inner.openExisting(schema: schema) }
    func close() async { await inner.close() }
    func transaction<T: Sendable>(
        isolation: IsolationLevel,
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await inner.transaction(isolation: isolation, block)
    }
    func captureInventorySnapshot(limits: InventorySnapshotLimits) async throws -> InventorySnapshot {
        try await inner.captureInventorySnapshot(limits: limits)
    }
    func currentSchemaVersion() async throws -> Int { try await inner.currentSchemaVersion() }
    func currentSchemaVersion(for kitID: String) async throws -> Int {
        try await inner.currentSchemaVersion(for: kitID)
    }
    func renameSchemaKit(from oldKitID: String, to newKitID: String) async throws -> SchemaKitRenameOutcome {
        try await inner.renameSchemaKit(from: oldKitID, to: newKitID)
    }
    func migrate(to schema: SchemaDeclaration) async throws { try await inner.migrate(to: schema) }
}

@Suite("referencesFor chunking", .serialized, .scratchDirectory)
struct ReferencesForChunkingTests {

    private let modelID = "random-indexing-v1"
    private let modelVersion = "1.1.0"
    private let otherVersion = "9.9.9"
    private let now = Date(timeIntervalSince1970: 1_755_500_000)
    /// More ids than one statement may bind (32,766 variables).
    private let variableCeilingIDs = 33_000

    private func contentID(_ i: Int) -> String { String(format: "content-%06d", i) }

    /// A file-backed storage holding a reference for `modelVersion` for each
    /// index in `stored`, and one for `otherVersion` (to show the generation
    /// filter holds across chunks).
    private func seededStorage(stored: [Int]) async throws -> any Storage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(
                url: TestScratch.directory
                    .appendingPathComponent("corpuskit-refs-\(UUID().uuidString).sqlite3"))))
        try await storage.migrate(to: CorpusProviderCountsStore.schemaDeclaration)
        let store = CorpusProviderCountsStore(storage: storage)
        let (modelID, modelVersion, otherVersion, now) =
            (self.modelID, self.modelVersion, self.otherVersion, self.now)
        let idFor: @Sendable (Int) -> String = { String(format: "content-%06d", $0) }
        // One transaction keeps fixture writes from paying one commit per reference.
        try await storage.transaction(isolation: .serializable) { txn in
            for i in stored {
                try await store.upsertReference(
                    PersistedCountsReference(
                        modelID: modelID, modelVersion: modelVersion, contentID: idFor(i),
                        revision: Int64(i), digest: "digest-\(i)", updatedAt: now),
                    into: txn.rowStore)
            }
            try await store.upsertReference(
                PersistedCountsReference(
                    modelID: modelID, modelVersion: otherVersion, contentID: idFor(0),
                    revision: 0, digest: "other", updatedAt: now),
                into: txn.rowStore)
        }
        return storage
    }

    /// The counts store over `seededStorage(stored:)`, read through the production lookup.
    private func seededStore(stored: [Int]) async throws -> CorpusProviderCountsStore {
        CorpusProviderCountsStore(storage: try await seededStorage(stored: stored))
    }

    /// Looks up ids 0..<count, of which only `stored` hold a reference: every
    /// stored reference comes back, and no other id does. The spot checks read
    /// the first, middle and last stored ids.
    private func lookUp(_ store: CorpusProviderCountsStore, count: Int, stored: [Int]) async throws {
        let ids = (0..<count).map(contentID)
        let found = try await store.referencesFor(
            modelID: modelID, modelVersion: modelVersion, contentIDs: ids)
        #expect(found.count == stored.count)
        #expect(Set(found.keys) == Set(stored.map(contentID)), "exactly the stored ids come back")
        for i in [stored[0], stored[stored.count / 2], stored[stored.count - 1]] {
            let reference = try #require(found[contentID(i)])
            #expect(reference.revision == Int64(i))
            #expect(reference.modelVersion == modelVersion)
        }
    }

    @Test("two thousand ids return every stored reference")
    func twoThousandIDs() async throws {
        // 2,000 distinct IDs span three InList.chunkSize (900) batches; a stored
        // reference every 20th id plus the last (101 rows) puts some in each batch.
        let count = 2_000
        let stored = Array(stride(from: 0, to: count, by: 20)) + [count - 1]
        try await lookUp(try await seededStore(stored: stored), count: count, stored: stored)
    }

    @Test("thirty-three thousand ids return every stored reference")
    func fortyThousandIDs() async throws {
        // A stored reference every 330 ids, the last id included: about 100 rows
        // across the whole bound list.
        let stored = Array(stride(from: 0, to: variableCeilingIDs, by: 330)) + [variableCeilingIDs - 1]
        try await lookUp(try await seededStore(stored: stored), count: variableCeilingIDs, stored: stored)
    }

    @Test("repeated ids return each reference once")
    func repeatedIDs() async throws {
        // Seed through the raw storage; the trace is attached only for the lookup.
        let storage = try await seededStorage(stored: Array(0..<900))
        let trace = InListTrace()
        let store = CorpusProviderCountsStore(storage: TracingStorage(inner: storage, trace: trace))
        // 901 entries: the 900 distinct ids, then id 0 again. The repeat is what
        // de-duplication exists for. Without it the lookup binds 901 ids and splits
        // them into a 900-id statement and a 1-id statement, so id 0's row is read
        // twice. The returned map still holds 900 entries, so only the statements
        // show the difference.
        let expected = Set((0..<900).map(contentID))
        let ids = (0..<900).map(contentID) + [contentID(0)]
        let found = try await store.referencesFor(
            modelID: modelID, modelVersion: modelVersion, contentIDs: ids)

        // The result: every distinct id once, with this generation's reference.
        // Id 0's 9.9.9 row carries digest "other"; it must not win.
        #expect(found.count == 900)
        #expect(Set(found.keys) == expected)
        for i in [0, 450, 899] {
            let reference = try #require(found[contentID(i)])
            #expect(reference.revision == Int64(i))
            #expect(reference.digest == "digest-\(i)")
            #expect(reference.modelVersion == modelVersion)
        }

        // The statements: one statement of 900 distinct ids, no repeat bound.
        #expect(trace.recorded.map(\.count) == [900])
        let sent = trace.recorded.flatMap { $0 }
        #expect(sent.count == 900)
        #expect(Set(sent) == expected)
    }

    @Test("empty and unknown ids")
    func emptyAndUnknown() async throws {
        // Only contentID(1) must exist for the mixed known/unknown lookup.
        let store = try await seededStore(stored: [0, 1])
        let none = try await store.referencesFor(
            modelID: modelID, modelVersion: modelVersion, contentIDs: [])
        #expect(none.isEmpty)
        let some = try await store.referencesFor(
            modelID: modelID, modelVersion: modelVersion,
            contentIDs: ["no-such-id", contentID(1)])
        #expect(some.count == 1)
    }
}

// PostgreSQLObserverTests+SubscribeAndDataset.swift
//
// PostgreSQLObserverTests: subscribe-first delivery and dataset appends
// (PostgreSQLObserverTests.swift holds the suite and its traits).

@testable import PersistenceKitPostgreSQL
import Foundation
import PersistenceKit
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLObserverTests {
    /// G7 (R4, K-354 note 3). A blob put written right after `observeBlobs` returns
    /// reaches that subscriber, in every round.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresBlobSubscribeFirst() async throws {
        try await withLiveStorage { storage in
            for round in 1...Self.subscribeFirstRounds {
                let stream = storage.observer.observeBlobs()
                let key = "subscribe-first-\(round)-\(UUID().uuidString)"
                try await storage.blobStore.put(key: key, bytes: Data(key.utf8))
                let sentinel = "sentinel-\(key)"
                try await storage.blobStore.put(key: sentinel, bytes: Data(sentinel.utf8))
                var iterator = stream.makeAsyncIterator()
                guard let change = await iterator.next() else {
                    Issue.record("round \(round) of \(Self.subscribeFirstRounds): the blob stream finished before the put of \(key) written right after observeBlobs returned")
                    return
                }
                guard change.key == key, change.event == .put else {
                    Issue.record("round \(round) of \(Self.subscribeFirstRounds): the first blob change was \(change.event) of \(change.key); expected the put of \(key) written right after observeBlobs returned")
                    return
                }
                let second = await iterator.next()
                #expect(second?.key == sentinel && second?.event == .put,
                        "round \(round): the sentinel must follow the target put")
            }
        }
    }

    /// G8 (K-354 note 3, SPEC B-11). A change committed before `observe` returns is
    /// not delivered to that subscriber. A change committed after it is delivered,
    /// in every round.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresSubscribeFirstDeliversOnlyChangesAfterObserve() async throws {
        try await withLiveStorage { storage in
            for round in 1...Self.subscribeFirstRounds {
                let before = UUID(), after = UUID()
                try await insertItem(storage.rowStore, before, "before")
                let stream = storage.observer.observe(table: "items", events: [.insert])
                try await insertItem(storage.rowStore, after, "after")
                let sentinel = UUID()
                try await insertItem(storage.rowStore, sentinel, "sentinel")
                var iterator = stream.makeAsyncIterator()
                guard let change = await iterator.next() else {
                    Issue.record("round \(round) of \(Self.subscribeFirstRounds): the stream finished before the insert of \(after) written after observe returned")
                    return
                }
                guard change.rowKey == after, change.event == .insert else {
                    Issue.record("round \(round) of \(Self.subscribeFirstRounds): the first change was \(change.event) of \(change.rowKey?.uuidString ?? "none"); expected the insert of \(after), since the insert of \(before) was committed before observe returned")
                    return
                }
                let second = await iterator.next()
                #expect(second?.rowKey == sentinel && second?.event == .insert,
                        "round \(round): the sentinel must follow the target insert")
            }
        }
    }

    /// G9 (R6, K-428, SPEC B-11, B-20). `appendRows` on a dataset emits one insert
    /// per appended row, on the dataset table, after its commit, with `changedColumns == nil`.
    /// The changes come in the SQLite dataset store's order: ascending primary key.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresDatasetAppendRowsEmitsPerRowChanges() async throws {
        try await withLiveStorage { storage in
            let id = UUID()
            let table = datasetTableName(id)
            try await storage.datasetStore.createDataset(id: id, schema: Self.datasetSchema, indexes: [])
            let collected = storage.observer.observe(table: table, events: [.insert])
            let keys = (0..<3).map { _ in UUID() }
            let rows: [[String: TypedValue]] = keys.map { ["row_id": .uuid($0), "v": .text("v")] }
            try await storage.datasetStore.appendRows(id: id, rows: rows)
            let changes = await pgObserverAwait(collected, on: storage, table: table)
            #expect(changes.count == 3, "one insert per appended row, got \(changes.count)")
            #expect(changes.allSatisfy { $0.table == table && $0.event == .insert },
                    "every change must be an insert on the dataset table \(table)")
            #expect(changes.allSatisfy { $0.changedColumns == nil },
                    "PostgreSQL dataset inserts must leave changedColumns unknown")
            let ascending = keys.sorted { $0.uuidString < $1.uuidString }
            #expect(changes.map(\.rowKey) == ascending.map { Optional($0) },
                    "the changes must carry the row_id keys in ascending primary-key order")
        }
    }

    /// G10 (K-428, SPEC B-14). Without a declared PK, two rows may share row_id.
    /// Warm the one-row keyed result, append its second match, and immediately
    /// require both rows. Without synchronous eviction the cache returns just one.
    @Test(.enabled(if: PostgreSQLTestDatabase.liveTestsNotSkipped, PostgreSQLTestDatabase.skippedMessage),
          .freshPostgreSQLDatabase)
    func postgresDatasetAppendRowsEvictsCachedRows() async throws {
        try await withLiveStorage(cache: Self.cacheConfig) { storage in
            let id = UUID()
            let table = datasetTableName(id)
            let schema = DatasetSchema(columns: [.uuid("row_id"), .text("v")], primaryKeyColumn: nil)
            try await storage.datasetStore.createDataset(id: id, schema: schema, indexes: [])
            // RowStore decodes through its declared schema, not DatasetStore's private
            // schema cache. Register the existing table's user columns before warming it.
            // CREATE TABLE IF NOT EXISTS preserves DatasetStore's synthetic __ds_pk.
            try await storage.open(schema: SchemaDeclaration(
                kitID: Self.schema.kitID, version: Self.schema.version,
                tables: [TableDeclaration(name: table, columns: schema.columns, primaryKey: [])]))
            let key = UUID()
            try await storage.datasetStore.appendRows(id: id, rows: [["row_id": .uuid(key), "v": .text("old")]])
            // Finish the first append's asynchronous invalidation before warming.
            // The second append must still evict synchronously, without a wait here.
            try #require(await storage.waitForCacheInvalidations(1))
            let byRowID = StoragePredicate.eq(Column(table: table, name: "row_id"), .uuid(key))
            let warm = try await storage.rowStore.query(table: table, where: byRowID)
            #expect(warm.count == 1, "the warm-up read must find the first row")
            let cache = try #require(storage.rowStore as? CachingRowStore)
            #expect(await cache.isCached(table: table, key: key),
                    "the keyed read must have cached the first row; the caching path is not on")
            try await storage.datasetStore.appendRows(id: id, rows: [["row_id": .uuid(key), "v": .text("new")]])
            let read = try await storage.rowStore.query(table: table, where: byRowID)
            #expect(read.count == 2, "appendRows must evict the cached one-row result before returning; got \(read.count)")
            #expect(Set(read.compactMap { row -> String? in
                guard case .text(let value) = row.values["v"] else { return nil }
                return value
            }) == Set(["old", "new"]), "both rows sharing row_id must read back through the cache")
        }
    }
}

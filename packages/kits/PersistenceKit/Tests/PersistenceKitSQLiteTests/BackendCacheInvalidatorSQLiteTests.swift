// BackendCacheInvalidatorSQLiteTests.swift
//
// SPEC B-14 on SQLiteStorage, behaviour tests (T1, T2). With caching enabled,
// the backend starts one CacheInvalidator over its own observer, subscribed to
// every table, before open returns. A write that bypasses the caching decorator
// therefore still evicts the hot-tier entry it makes stale.
//
// The foreign write goes through the internal base row store (`storage.backend`),
// so the decorator sees no public write. Each round waits for the invalidator
// to consume the write, then checks the caching handle once for the new value.
//
// The lifecycle tests (T3, T4) are in BackendCacheInvalidatorLifecycleSQLiteTests.swift.

import Foundation
import Testing
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("BackendCacheInvalidatorSQLiteTests", .persistenceScratchDirectory)
struct BackendCacheInvalidatorSQLiteTests {

    /// Rounds per test. Each round uses a fresh row, so a stale entry from one
    /// round cannot mask the next.
    private static let rounds = 50

    private static let cacheConfig = EstateCacheConfig(
        enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2
    )

    /// The schema present at open. It has no `things` table.
    private static let anchorSchema = SchemaDeclaration(
        kitID: "BackendCacheInvalidatorAnchor",
        version: 1,
        tables: [
            TableDeclaration(
                name: "anchor",
                columns: [.uuid("id"), .text("name", nullable: true)],
                primaryKey: ["id"]
            )
        ]
    )

    /// The table the rounds write. T1 opens it; T2 creates it with a later migrate.
    private static let thingsSchema = SchemaDeclaration(
        kitID: "BackendCacheInvalidatorThings",
        version: 1,
        tables: [
            TableDeclaration(
                name: "things",
                columns: [.uuid("id"), .text("name", nullable: true)],
                primaryKey: ["id"]
            )
        ]
    )

    /// T1 (R-14). A foreign write evicts a row the hot tier holds, on SQLite,
    /// with no public write. Only the backend's invalidator can do it.
    @Test("R-14: a foreign write through the base store evicts the cached row with no public write")
    func backendInvalidatorEvictsOnForeignWrite() async throws {
        let storage = try Self.makeCachingStorage(file: "backend-invalidator-foreign-write.sqlite")
        try await storage.open(schema: Self.thingsSchema)
        try await Self.runForeignWriteRounds(storage)
    }

    /// T2 (R-14). The same, for a table that a later migrate creates after open.
    /// An invalidator that subscribed only to the tables present at open would
    /// miss it.
    @Test("R-14: a foreign write to a table created after open evicts the cached row")
    func backendInvalidatorCoversTableCreatedAfterOpen() async throws {
        let storage = try Self.makeCachingStorage(file: "backend-invalidator-later-table.sqlite")
        try await storage.open(schema: Self.anchorSchema)
        try await storage.migrate(to: Self.thingsSchema)
        try await Self.runForeignWriteRounds(storage)
    }

    /// A SQLite storage with caching enabled, on a fresh scratch file.
    private static func makeCachingStorage(file: String) throws -> SQLiteStorage {
        try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: PersistenceScratchDirectory.url(file), busyTimeout: 5.0),
            cacheConfig: Self.cacheConfig
        ))
    }

    /// Runs `rounds` rounds on `storage`. The storage must have caching enabled
    /// and must have `things` open, then closes it. Before each foreign write, a
    /// round asserts that its row is in the hot tier (F-7): an eviction test
    /// passes only if there was an entry to evict.
    private static func runForeignWriteRounds(_ storage: SQLiteStorage) async throws {
        let cache = try #require(
            storage.rowStore as? CachingRowStore,
            "caching is enabled, so the public row store is the caching decorator"
        )
        let invalidator = try #require(storage.cacheInvalidator)
        let handle: any RowStore = cache
        // The internal base store. Its writes bypass the decorator.
        let base = SQLiteRowStore(backend: storage.backend)

        // Seed every round's row, then settle the seeds' invalidations before the
        // first round. An insert's invalidation runs asynchronously and bumps the
        // eviction generation, which refuses the admission of a warm read in flight
        // across it. Without the settle, a round's warm-up could fail for that reason
        // alone, and the F-7 check would fail for a reason unrelated to the foreign write.
        var ids: [UUID] = []
        for _ in 1...rounds {
            let id = UUID()
            _ = try await handle.insert(table: "things", values: ["id": .uuid(id), "name": .text("a")])
            ids.append(id)
        }
        guard await invalidator.waitForConsumedChanges(rounds) else {
            Issue.record("the seed invalidations were not consumed")
            await storage.close()
            return
        }

        for (index, id) in ids.enumerated() {
            let round = index + 1
            // Seed invalidations are consumed, so this read can admit the row
            // without a pending event evicting it across admission (F-7).
            let warmRows = try await handle.query(table: "things", where: predicate(id)).count
            guard await cache.isCached(table: "things", key: id) else {
                Issue.record("round \(round) of \(rounds): the warm-up did not leave the row in the hot tier, so the foreign write would not test eviction")
                break
            }
            guard warmRows == 1 else {
                Issue.record("round \(round) of \(rounds): the warm-up read returned \(warmRows) rows, expected 1")
                break
            }

            // The foreign write goes through the base store, so the decorator sees
            // no public write and does not evict. In Swift, B-14 is a second line of
            // defence: B-13 evicts synchronously on public writes, transaction ends,
            // schema evolution and merges, so the row this write makes stale is
            // evicted only by the backend's CacheInvalidator.
            // That is the case this test covers.
            let updated = try await base.update(
                table: "things", values: ["name": .text("b")], where: predicate(id)
            )
            guard updated == 1 else {
                Issue.record("round \(round) of \(rounds): the foreign write updated \(updated) rows, expected 1")
                break
            }

            guard await invalidator.waitForConsumedChanges(rounds + round) else {
                Issue.record("round \(round) of \(rounds): the foreign write was not consumed")
                break
            }
            let rows = try await handle.query(table: "things", where: predicate(id))
            if rows.first?["name"] != .text("b") {
                Issue.record("round \(round) of \(rounds): the caching handle must read b after consuming the foreign write, got \(String(describing: rows.first?["name"]))")
                break
            }
        }
        await storage.close()
    }

    private static func predicate(_ id: UUID) -> StoragePredicate {
        .eq(Column(table: "things", name: "id"), .uuid(id))
    }

}

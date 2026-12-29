// MergeShardCacheTests.swift
//
// PERSISTENCEKIT_SPEC B-13 and B-14, finding F-8 (K-397). `SQLiteStorage.mergeShard`
// runs the caller's raw SQL on the estate connection. That SQL emits no TableChange,
// so the backend's CacheInvalidator never sees it, and the merge did not touch the
// caching decorator's hot tier: a row the merge overwrote could be read back stale.
// The merge evicts the storage's own present-read cache, so a read after it returns
// the merged value at once. The merge's eviction is synchronous with the merge.
// Each estate is seeded and closed with caching disabled before its caching handle
// is opened. No invalidator exists during the seed write, so no seed invalidation
// can remain pending when the row is warmed and asserted cached before the merge.
//
// The merge's own mechanics (attach, copy, detach, the shard file) are in MergeShardTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

@Suite("SQLite mergeShard and the caching hot tier", .persistenceScratchDirectory)
struct MergeShardCacheTests {

    private static let cacheConfig = EstateCacheConfig(
        enabled: true, ceilingBytes: 1_000_000, sensitivityThreshold: 2
    )

    /// A table keyed by UUID, so a single-key read is admitted to the hot tier.
    private static let thingsSchema = SchemaDeclaration(
        kitID: "MergeShardCache",
        version: 1,
        tables: [
            TableDeclaration(
                name: "things",
                columns: [.uuid("id"), .text("name", nullable: true)],
                primaryKey: ["id"]
            )
        ]
    )

    /// Copies every shard row over the estate's row with the same key.
    private static let copyThings = "INSERT OR REPLACE INTO main.things SELECT * FROM shard.things"

    /// An estate with caching enabled, opened with `things`, at `url`.
    private func makeCachingStorage(_ url: URL) async throws -> SQLiteStorage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), cacheConfig: Self.cacheConfig
        ))
        try await storage.open(schema: Self.thingsSchema)
        return storage
    }

    /// Seeds an estate or shard with one `things` row and closes it. Caching is
    /// disabled, so the seed write cannot enqueue an invalidation for a later handle.
    private func writeUncachedEstate(_ url: URL, id: UUID, name: String) async throws {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5), cacheConfig: .disabled
        ))
        try await storage.open(schema: Self.thingsSchema)
        _ = try await storage.rowStore.insert(table: "things", values: ["id": .uuid(id), "name": .text(name)])
        await storage.close()
    }

    private func predicate(_ id: UUID) -> StoragePredicate {
        .eq(Column(table: "things", name: "id"), .uuid(id))
    }

    /// The `name` of row `id` as `storage` reads it, or nil when the row is absent.
    private func name(_ storage: any Storage, _ id: UUID) async throws -> String? {
        let rows = try await storage.rowStore.query(
            table: "things", where: predicate(id), orderBy: [], limit: 1, offset: nil
        )
        guard case .text(let text)? = rows.first?["name"] else { return nil }
        return text
    }

    /// F-8 (K-397). A row that `mergeShard` overwrites is read back with its
    /// merged value on the next read, not served stale from the hot tier. Red
    /// before the fix: the warm entry still holds the estate's old name after the
    /// merge, because the merge touched no cache entry and emitted no TableChange.
    /// The failure message shows the value the read returned.
    @Test("F-8: a row overwritten by mergeShard reads back its merged value at once")
    func mergeShardEvictsCachedRow() async throws {
        let dir = try PersistenceScratchDirectory.directory("merge-shard-cache-evicts")
        let estateURL = dir.appendingPathComponent("estate.sqlite")
        let id = UUID()
        try await writeUncachedEstate(estateURL, id: id, name: "a")
        let estate = try await makeCachingStorage(estateURL)
        let cache = try #require(estate.rowStore as? CachingRowStore)

        let shard = dir.appendingPathComponent("estate.shard.sqlite")
        try await writeUncachedEstate(shard, id: id, name: "b")

        // No seed invalidation can evict this entry after the warm-up read.
        #expect(try await name(estate, id) == "a", "the warm-up read sees the estate's own row")
        try #require(await cache.isCached(table: "things", key: id),
                     "the warm-up read must leave the row in the hot tier before the merge")
        try await estate.mergeShard(url: shard, copySQL: [Self.copyThings])

        let merged = try await name(estate, id)
        let shown = merged ?? "no row"
        #expect(merged == "b",
                "the merge overwrote the row, so the next read must return the merged value, not the cached one (the read returned \"\(shown)\")")
        await estate.close()
    }

    /// F-8, failure path (control). A merge whose copy throws is rolled back, so
    /// the row keeps its estate value and the hot tier still agrees with the store.
    /// Green before and after the fix. It covers the rollback path only: a copy
    /// that throws after its rows are durable is not reachable through the public
    /// API, because a copy failure rolls back the merge's transaction.
    @Test("F-8: a merge whose copy throws leaves the hot tier agreeing with the rolled-back store")
    func failingMergeLeavesCacheAgreeingWithStore() async throws {
        let dir = try PersistenceScratchDirectory.directory("merge-shard-cache-throws")
        let estateURL = dir.appendingPathComponent("estate.sqlite")
        let id = UUID()
        try await writeUncachedEstate(estateURL, id: id, name: "a")
        let estate = try await makeCachingStorage(estateURL)
        let cache = try #require(estate.rowStore as? CachingRowStore)

        let shard = dir.appendingPathComponent("estate.shard.sqlite")
        try await writeUncachedEstate(shard, id: id, name: "b")

        #expect(try await name(estate, id) == "a", "the warm-up read sees the estate's own row")
        try #require(await cache.isCached(table: "things", key: id),
                     "the warm-up read must leave the row in the hot tier before the failing merge")
        await #expect(throws: (any Error).self, "the second statement must fail the merge") {
            try await estate.mergeShard(url: shard, copySQL: [
                Self.copyThings, "INSERT INTO no_such_table SELECT * FROM shard.things"])
        }

        #expect(try await name(estate, id) == "a",
                "the copy was rolled back, so the row keeps its estate value and the hot tier agrees")
        await estate.close()
    }
}

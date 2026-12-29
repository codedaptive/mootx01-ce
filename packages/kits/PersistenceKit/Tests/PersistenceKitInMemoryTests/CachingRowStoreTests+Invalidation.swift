// CachingRowStoreTests+Invalidation.swift
//
// CachingRowStoreTests: write-through and StorageObserver-driven invalidation.
// The suite and its fixtures are in CachingRowStoreTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory

extension CachingRowStoreTests {

    // MARK: — Write-through invalidation

    @Test("update via CachingRowStore invalidates the cached entry")
    func updateInvalidatesCache() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("before")]
        )
        let p = idPredicate(id)

        // Populate cache
        _ = try await caching.query(table: "things", where: p)

        // Update through CachingRowStore → invalidates cache
        _ = try await caching.update(
            table: "things",
            values: ["name": .text("after")],
            where: p
        )

        // Next query falls through to backing (cache is clear) → gets updated row
        let updated = try await caching.query(table: "things", where: p)
        #expect(updated.count == 1)
        #expect(updated[0]["name"] == .text("after"))
    }

    @Test("delete via CachingRowStore invalidates the cached entry")
    func deleteInvalidatesCache() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("exists")]
        )
        let p = idPredicate(id)

        _ = try await caching.query(table: "things", where: p)
        _ = try await caching.delete(table: "things", where: p)

        let after = try await caching.query(table: "things", where: p)
        #expect(after.count == 0, "deleted row must not be returned from cache")
    }

    @Test("upsert via CachingRowStore invalidates the cached entry")
    func upsertInvalidatesCache() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("initial")]
        )
        let p = idPredicate(id)

        _ = try await caching.query(table: "things", where: p)

        // Upsert updates the existing row through CachingRowStore
        _ = try await caching.upsert(
            table: "things",
            values: ["id": .uuid(id), "name": .text("updated")],
            conflictColumns: ["id"]
        )

        let after = try await caching.query(table: "things", where: p)
        #expect(after.count == 1)
        #expect(after[0]["name"] == .text("updated"))
    }

    // MARK: — StorageObserver-driven invalidation

    @Test("StorageObserver event from external write invalidates cached entry")
    func observerEventInvalidatesCache() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("cached")]
        )
        let p = idPredicate(id)

        // Populate cache
        _ = try await caching.query(table: "things", where: p)

        let invalidator = CacheInvalidator(
            cache: caching,
            observer: storage.observer,
            tables: ["things"]
        )
        defer { invalidator.cancel() }

        // Delete directly through the backing store (bypasses CachingRowStore).
        // The backing observer fires, CacheInvalidator receives the event.
        _ = try await storage.rowStore.delete(table: "things", where: p)

        #expect(await invalidator.waitForConsumedChanges(1), "the delete must be consumed")
        #expect(try await caching.query(table: "things", where: p).isEmpty,
                "observer-driven invalidation must clear the cache entry")
    }
}

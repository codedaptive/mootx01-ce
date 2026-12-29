// CachingRowStoreTests.swift
//
// Tests for CachingRowStore and CacheInvalidator.
// Verifies: cache hit/miss, sensitivity gate, write-through invalidation,
// observer-driven invalidation, and LRU eviction.
//
// Cache-miss/hit and sensitivity tests work by populating the cache via a
// query, then deleting the row from the backing store directly (bypassing
// CachingRowStore). A subsequent query returns from cache (hit) or falls
// through to the now-empty backing store (miss/invalidated). Write-through
// (update/delete/upsert via CachingRowStore) and observer-driven invalidation
// tests use a different approach: they mutate through the caching layer or fire
// a StorageObserver event and verify the cache is cleared without backing-store
// deletion.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC and the like) are published by
// SubstrateTypes / SubstrateKernel / SubstrateML; do not reimplement them here.
// ─────────────────────────────────────────────────────────────────

@Suite("CachingRowStoreTests")
struct CachingRowStoreTests {

    // MARK: — Fixtures

    static let schema = SchemaDeclaration(
        kitID: "CacheTest",
        version: 1,
        tables: [
            TableDeclaration(
                name: "things",
                columns: [
                    .uuid("id"),
                    .text("name", nullable: true),
                    .int("provenance", nullable: true),
                ],
                primaryKey: ["id"]
            )
        ]
    )

    func makeStorage() async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        try await storage.open(schema: Self.schema)
        return storage
    }

    func makeCaching(
        backing: any RowStore,
        ceilingBytes: Int = 10_000_000,
        threshold: Int = 2
    ) -> CachingRowStore {
        CachingRowStore(
            backing: backing,
            config: EstateCacheConfig(
                enabled: true,
                ceilingBytes: ceilingBytes,
                sensitivityThreshold: threshold
            )
        )
    }

    /// Encode a sensitivity ordinal into the `provenance` bitmap column value.
    /// Ordinals: 0=Normal, 1=Elevated, 2=Restricted, 3=Secret — matching the
    /// `Sensitivity` cases in LocusKit's `Provenance.swift`. Sensitivity lives in
    /// bits 30–35 of the provenance bitmap (scale-gapped per cookbook §2.5 v0.6:
    /// Normal=0, Elevated=16, Restricted=32, Secret=48).
    func provenance(level: Int) -> TypedValue {
        let scaleGapped = Int64(level * 16)  // ordinal → scale-gapped raw value
        return .int(scaleGapped << 30)       // place in bits 30–35
    }

    func idPredicate(table: String = "things", _ id: UUID) -> StoragePredicate {
        .eq(Column(table: table, name: "id"), .uuid(id))
    }

    @Test func countGroupedForwardsToBacking() async throws {
        let storage = try await makeStorage()
        defer { Task { await storage.close() } }
        let caching: any RowStore = makeCaching(backing: storage.rowStore)
        for name in ["A", "a"] {
            _ = try await storage.rowStore.insert(
                table: "things", values: ["id": .uuid(UUID()), "name": .text(name)])
        }
        let expected = [RowGroupCount(key: "a", count: 2)]
        let backing = try await storage.rowStore.countGrouped(
            table: "things", groupBy: .asciiLowercased("name"), where: nil)
        let result = try await caching.countGrouped(
            table: "things", groupBy: .asciiLowercased("name"), where: nil)
        #expect(backing == expected)
        #expect(result == expected)
    }

    // MARK: — Cache miss / hit

    @Test("Cache miss falls through to backing store")
    func cacheMissFallsThroughToBacking() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("alice")]
        )

        let rows = try await caching.query(
            table: "things", where: idPredicate(id)
        )
        #expect(rows.count == 1)
        #expect(rows[0]["name"] == .text("alice"))
    }

    @Test("Cache miss populates the hot tier for subsequent hits")
    func cacheMissPopulatesHotTier() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("bob")]
        )
        let p = idPredicate(id)

        // First query: miss → populates
        _ = try await caching.query(table: "things", where: p)

        // Delete from backing store directly (bypasses CachingRowStore, no
        // automatic invalidation) — if the cache is populated, the next query
        // returns the pre-delete snapshot from cache.
        _ = try await storage.rowStore.delete(table: "things", where: p)

        // Second query: cache hit → returns the cached row
        let hit = try await caching.query(table: "things", where: p)
        #expect(hit.count == 1, "second query should hit the cache")
        #expect(hit[0]["name"] == .text("bob"))
    }

    @Test("Cache hit returns same result as backing store")
    func cacheHitMatchesBackingResult() async throws {
        let storage = try await makeStorage()
        let caching = makeCaching(backing: storage.rowStore)
        let id = UUID()

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(id), "name": .text("charlie")]
        )
        let p = idPredicate(id)

        // Miss: populate from backing
        let fromBacking = try await caching.query(table: "things", where: p)
        // Hit: return from cache
        let fromCache = try await caching.query(table: "things", where: p)

        #expect(fromBacking.count == fromCache.count)
        #expect(fromBacking[0]["name"] == fromCache[0]["name"])
    }
}

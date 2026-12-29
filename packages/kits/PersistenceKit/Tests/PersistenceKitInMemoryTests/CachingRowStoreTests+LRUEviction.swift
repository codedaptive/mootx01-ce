// CachingRowStoreTests+LRUEviction.swift
//
// CachingRowStoreTests: LRU eviction. The suite and its fixtures are in
// CachingRowStoreTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory

extension CachingRowStoreTests {

    // MARK: — LRU eviction

    @Test("LRU eviction fires when byte ceiling is exceeded")
    func lruEvictionFiresOnCeilingExceeded() async throws {
        let storage = try await makeStorage()

        // Row bytes estimate: 64 (overhead) + "id"(2)+8 + UUID(24) + "name"(4)+8 + "alice"(5)+16 = 131
        // Ceiling = 200 → first row admitted, second triggers eviction of first.
        let caching = CachingRowStore(
            backing: storage.rowStore,
            config: EstateCacheConfig(enabled: true, ceilingBytes: 200, sensitivityThreshold: 2)
        )

        let idA = UUID(), idB = UUID()
        let pA = idPredicate(idA), pB = idPredicate(idB)

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(idA), "name": .text("alice")]
        )
        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(idB), "name": .text("bob")]
        )

        // Populate A (LRU = A)
        _ = try await caching.query(table: "things", where: pA)
        // Populate B → ceiling exceeded → A evicted, B cached
        _ = try await caching.query(table: "things", where: pB)

        // Delete both from backing to expose cache hits vs misses
        _ = try await storage.rowStore.delete(table: "things", where: pA)
        _ = try await storage.rowStore.delete(table: "things", where: pB)

        // B: still in cache → hit
        let resultB = try await caching.query(table: "things", where: pB)
        #expect(resultB.count == 1, "B was admitted last and should still be in cache")

        // A: evicted → miss → backing has nothing (deleted) → empty
        let resultA = try await caching.query(table: "things", where: pA)
        #expect(resultA.count == 0, "A was evicted by LRU; backing returns nothing after delete")
    }

    @Test("Evicted row falls through to backing store on next read")
    func evictedRowFallsThroughToBacking() async throws {
        let storage = try await makeStorage()
        let caching = CachingRowStore(
            backing: storage.rowStore,
            config: EstateCacheConfig(enabled: true, ceilingBytes: 200, sensitivityThreshold: 2)
        )

        let idA = UUID(), idB = UUID()
        let pA = idPredicate(idA), pB = idPredicate(idB)

        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(idA), "name": .text("first")]
        )
        _ = try await storage.rowStore.insert(
            table: "things", values: ["id": .uuid(idB), "name": .text("second")]
        )

        // Populate A, then B (A gets evicted). Backing still has both rows.
        _ = try await caching.query(table: "things", where: pA)
        _ = try await caching.query(table: "things", where: pB)

        // A was evicted but the backing store still has it → fall through returns it
        let resultA = try await caching.query(table: "things", where: pA)
        #expect(resultA.count == 1, "evicted row still readable via backing store")
        #expect(resultA[0]["name"] == .text("first"))
    }
}

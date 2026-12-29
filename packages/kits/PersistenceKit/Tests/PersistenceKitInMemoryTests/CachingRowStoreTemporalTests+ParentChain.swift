// CachingRowStoreTemporalTests+ParentChain.swift
//
// CachingRowStoreTemporalTests: parent-chain invalidation. The suite and its
// fixtures are in CachingRowStoreTemporalTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes

extension CachingRowStoreTemporalTests {

    // MARK: — Parent-chain invalidation

    @Test("Write with registered parent-chain callback evicts parent chain entries")
    func writeEvictsParentChain() async throws {
        let storage = try await makeStorage()

        let roomID = UUID()
        let wingID = UUID()

        // Parent-chain callback: for any write to "things", returns
        // the room and wing as parent handles whose cached aggregates
        // should be invalidated.
        let provider: ParentChainProvider = { _, _ in
            [
                RowHandle(table: "nodes", key: roomID),
                RowHandle(table: "nodes", key: wingID),
            ]
        }

        let caching = makeCaching(backing: storage.rowStore, parentChainProvider: provider)

        // Insert parent nodes and populate their cache entries
        _ = try await storage.rowStore.insert(
            table: "nodes", values: ["id": .uuid(roomID), "merkle_root": .text("room-hash")]
        )
        _ = try await storage.rowStore.insert(
            table: "nodes", values: ["id": .uuid(wingID), "merkle_root": .text("wing-hash")]
        )

        let roomPred = idPredicate(table: "nodes", roomID)
        let wingPred = idPredicate(table: "nodes", wingID)

        // Populate cache for both parent nodes
        _ = try await caching.query(table: "nodes", where: roomPred)
        _ = try await caching.query(table: "nodes", where: wingPred)

        // Update the parent node values in backing store directly (simulating
        // a re-computed Merkle root that hasn't gone through CachingRowStore)
        _ = try await storage.rowStore.update(
            table: "nodes", values: ["merkle_root": .text("room-hash-v2")], where: roomPred
        )
        _ = try await storage.rowStore.update(
            table: "nodes", values: ["merkle_root": .text("wing-hash-v2")], where: wingPred
        )

        // Insert a child row through CachingRowStore. This triggers the
        // parent-chain callback, which evicts room and wing cache entries
        let childID = UUID()
        _ = try await caching.insert(
            table: "things", values: ["id": .uuid(childID), "name": .text("child")]
        )

        // Room and wing cache entries should be evicted; next query falls
        // through to backing store which has the updated values
        let roomAfter = try await caching.query(table: "nodes", where: roomPred)
        #expect(roomAfter.count == 1)
        #expect(roomAfter[0]["merkle_root"] == .text("room-hash-v2"),
                "room cache entry evicted by parent-chain invalidation")

        let wingAfter = try await caching.query(table: "nodes", where: wingPred)
        #expect(wingAfter.count == 1)
        #expect(wingAfter[0]["merkle_root"] == .text("wing-hash-v2"),
                "wing cache entry evicted by parent-chain invalidation")
    }

    @Test("Write without parent-chain callback does not fire chain invalidation")
    func writeWithoutCallbackNoChainInvalidation() async throws {
        let storage = try await makeStorage()

        // No parent-chain provider — backward-compatible behavior
        let caching = makeCaching(backing: storage.rowStore, parentChainProvider: nil)

        let nodeID = UUID()
        _ = try await storage.rowStore.insert(
            table: "nodes", values: ["id": .uuid(nodeID), "merkle_root": .text("hash-v1")]
        )
        let nodePred = idPredicate(table: "nodes", nodeID)

        // Populate node cache entry
        _ = try await caching.query(table: "nodes", where: nodePred)

        // Insert a child row (no callback registered)
        let childID = UUID()
        _ = try await caching.insert(
            table: "things", values: ["id": .uuid(childID), "name": .text("child")]
        )

        // Delete node from backing to test whether cache entry survives
        _ = try await storage.rowStore.delete(table: "nodes", where: nodePred)

        // Node cache entry should still be present (not evicted)
        let nodeAfter = try await caching.query(table: "nodes", where: nodePred)
        #expect(nodeAfter.count == 1, "no callback → node cache entry survives")
        #expect(nodeAfter[0]["merkle_root"] == .text("hash-v1"))
    }

    @Test("External invalidation also fires parent-chain callback")
    func externalInvalidationFiresChain() async throws {
        let storage = try await makeStorage()

        let roomID = UUID()
        let provider: ParentChainProvider = { _, _ in
            [RowHandle(table: "nodes", key: roomID)]
        }

        let caching = makeCaching(backing: storage.rowStore, parentChainProvider: provider)

        // Insert and cache the room node
        _ = try await storage.rowStore.insert(
            table: "nodes", values: ["id": .uuid(roomID), "merkle_root": .text("hash")]
        )
        _ = try await caching.query(
            table: "nodes", where: idPredicate(table: "nodes", roomID)
        )

        // Update room in backing directly
        _ = try await storage.rowStore.update(
            table: "nodes",
            values: ["merkle_root": .text("hash-v2")],
            where: idPredicate(table: "nodes", roomID)
        )

        // External invalidation (simulating CacheInvalidator path)
        let childID = UUID()
        await caching.invalidate(table: "things", key: childID)

        // Room cache should be evicted
        let roomAfter = try await caching.query(
            table: "nodes", where: idPredicate(table: "nodes", roomID)
        )
        #expect(roomAfter[0]["merkle_root"] == .text("hash-v2"),
                "external invalidation also fires parent-chain callback")
    }
}

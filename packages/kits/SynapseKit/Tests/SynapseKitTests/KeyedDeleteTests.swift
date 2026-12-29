// KeyedDeleteTests.swift
//
// Deleting one vector of N resolves its resident slot through the
// brute-force index's per-item slot map: exactly that slot is tombstoned,
// and the array is neither scanned nor copied per delete.

import Testing
import EngramLib
import PersistenceKit
import Foundation
@testable import SynapseKit

@Suite("KeyedDelete", .serialized, .scratchDirectory)
struct KeyedDeleteTests {

    private func engram(_ seed: UInt64) -> Engram {
        Engram(blocks: seed, seed &* 3, seed &* 5, seed &* 7)
    }

    /// N keyed removals against an unchanged array build the slot map once,
    /// tombstone exactly the named slots, and leave an item's other vectors live.
    @Test func removeTombstonesNamedSlotsViaOneSlotMapBuild() async throws {
        let index = BruteForceIndex()
        for i in 0..<50 {
            let key = VectorRecordKey(itemID: "item-\(i)", vectorIndex: 0, modelID: "m", modelVersion: "1")
            try await index.add(key: key, vector: VectorPayload(engram: engram(UInt64(i))))
        }
        let sibling = VectorRecordKey(itemID: "item-7", vectorIndex: 1, modelID: "m", modelVersion: "1")
        try await index.add(key: sibling, vector: VectorPayload(engram: engram(99)))

        for i in [3, 7, 20] {
            try await index.remove(
                key: VectorRecordKey(itemID: "item-\(i)", vectorIndex: 0, modelID: "m", modelVersion: "1"))
        }
        #expect(await index.slotMapBuildCountForTesting() == 1)
        let snap = await index.currentSnapshot()
        let dead = (0..<Int(snap.count)).filter { snap.isTombstoned($0) }
        #expect(dead == [3, 7, 20])
        #expect(await index.liveKeys(forItemID: "item-7") == [sibling])

        // Replacing the array drops the map; the next lookup rebuilds it.
        await index.build(from: snap)
        _ = await index.liveKeys(forItemID: "item-0")
        #expect(await index.slotMapBuildCountForTesting() == 2)
    }

    /// Store level: deleting one vector tombstones exactly its resident slot.
    @Test func deleteVectorTombstonesExactlyOneResidentSlot() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        for i in 0..<40 {
            try await store.addVector(
                itemID: "item-\(i)", engram: engram(UInt64(i + 1)),
                modelID: "minilm", modelVersion: "1.0.0", filedAt: now)
        }
        _ = try await store.findNearest(probe: engram(1), modelID: "minilm", limit: 3)
        let before = await store.snapshotForTesting()
        let deadBefore = Set((0..<Int(before.count)).filter { before.isTombstoned($0) })

        try await store.deleteVector(itemID: "item-13", modelID: "minilm")

        let after = await store.snapshotForTesting()
        let newlyDead = (0..<Int(after.count))
            .filter { after.isTombstoned($0) && !deadBefore.contains($0) }
            .map { after.keys[$0].itemID }
        #expect(newlyDead == ["item-13"])
        #expect(after.liveCount == before.liveCount - 1)
    }
}

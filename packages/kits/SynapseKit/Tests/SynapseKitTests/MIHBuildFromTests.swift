// MIHBuildFromTests.swift
//
// MIHIndex bulk build from a resident array. MIH fixtures: SynapseKitTestSupport+IndexMIH.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - Suite 4: build(from:) round-trip

/// build(from: ResidentVectorArray) produces the same results as add()
/// calls, exercising the second construction path.
@Suite("MIHIndex build(from:) round-trip", .serialized, .scratchDirectory)
struct MIHBuildFromTests {
    @Test func buildFromArrayEqualsAddCalls() async throws {
        let e1 = Engram(blocks: 1, 0, 0, 0)
        let e2 = Engram(blocks: 3, 0, 0, 0)
        let e3 = Engram(blocks: 0x0F, 0, 0, 0)
        let k1 = key("item-1")
        let k2 = key("item-2")
        let k3 = key("item-3")

        // Path A: add() calls.
        let mihA = MIHIndex(bandCount: .m4)
        try await mihA.add(key: k1, vector: VectorPayload(engram: e1))
        try await mihA.add(key: k2, vector: VectorPayload(engram: e2))
        try await mihA.add(key: k3, vector: VectorPayload(engram: e3))
        let hitsA = try await mihA.search(probe: zeroPayload, metric: .hamming, k: 3, filter: nil)

        // Path B: build(from: ResidentVectorArray).
        let storage = e1.wireBytes + e2.wireBytes + e3.wireBytes
        let tombstones = [UInt64](repeating: 0, count: 1)
        let partitions = ResidentVectorArray.buildPartitions(keys: [k1, k2, k3])
        let arr = ResidentVectorArray(
            kind: .binary, stride: 32, count: 3,
            storage: Data(storage), keys: [k1, k2, k3],
            modelPartitions: partitions, tombstones: tombstones
        )
        let mihB = MIHIndex(bandCount: .m4)
        await mihB.build(from: arr)
        let hitsB = try await mihB.search(probe: zeroPayload, metric: .hamming, k: 3, filter: nil)

        assertHitsIdentical(hitsA, hitsB, context: "build-from-array")
    }

    @Test func buildFromRespectsTombstones() async throws {
        // Tombstone slot 1 (item-2). build(from:) should skip it.
        let e1 = Engram(blocks: 0, 0, 0, 0)
        let e2 = Engram(blocks: 1, 0, 0, 0)  // tombstoned — should not appear
        let e3 = Engram(blocks: 3, 0, 0, 0)
        let k1 = key("item-1")
        let k2 = key("item-2")
        let k3 = key("item-3")
        let storage = e1.wireBytes + e2.wireBytes + e3.wireBytes
        // Set bit 1 in the tombstone bitmap to tombstone slot 1.
        let tombstones: [UInt64] = [2]  // bit 1 = 0b10 = 2
        let partitions = ResidentVectorArray.buildPartitions(keys: [k1, k2, k3])
        let arr = ResidentVectorArray(
            kind: .binary, stride: 32, count: 3,
            storage: Data(storage), keys: [k1, k2, k3],
            modelPartitions: partitions, tombstones: tombstones
        )
        let mih = MIHIndex(bandCount: .m4)
        await mih.build(from: arr)
        let hits = try await mih.search(probe: zeroPayload, metric: .hamming, k: 3, filter: nil)
        // item-2 was tombstoned; only item-1 (dist=0) and item-3 (dist=2) should appear.
        #expect(hits.count == 2)
        let ids = hits.map(\.key.itemID)
        #expect(!ids.contains("item-2"), "tombstoned item-2 should not appear")
        #expect(ids.contains("item-1"))
        #expect(ids.contains("item-3"))
    }
}

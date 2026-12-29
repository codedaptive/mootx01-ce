// BruteForceIndexTests+DeleteAndBuild.swift
//
// BruteForceIndex: canonical vector 5 (delete then query) and bulk build. The
// suite: BruteForceIndexTests.swift. Fixtures: SynapseKitTestSupport+IndexBruteForce.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension BruteForceIndexTests {
    /// MIH-5: delete then query. Remove id-4, then query; expect id-2 at
    /// dist=3 in second place.
    @Test func mih_vector5_delete_then_query() async throws {
        let codes: [(String, Engram)] = [
            ("id-1", Engram(blocks: 0, 0, 0, 0)),
            ("id-2", Engram(blocks: 7, 0, 0, 0)),
            ("id-3", Engram(blocks: 0xFF, 0, 0, 0)),
            ("id-4", Engram(blocks: 0, 0, 0, 0x8000_0000_0000_0000)),
        ]
        let index = BruteForceIndex()
        for (itemID, e) in codes {
            try await index.add(key: key(itemID), vector: binaryPayload(e))
        }
        try await index.remove(key: key("id-4"))

        let hits = try await index.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 2,
            filter: nil
        )
        #expect(hits.count == 2)
        #expect(hits[0].key.itemID == "id-1")
        #expect(hits[0].hammingDistance == 0)
        #expect(hits[1].key.itemID == "id-2")
        #expect(hits[1].hammingDistance == 3)
    }

    // MARK: — build(from:) round-trip

    /// build(from:) with a ResidentVectorArray produces the same results
    /// as add() calls, verifying the two mutation paths are equivalent.
    @Test func buildFromArrayEqualsAddCalls() async throws {
        let e1 = Engram(blocks: 1, 0, 0, 0)
        let e2 = Engram(blocks: 3, 0, 0, 0)
        let k1 = key("item-1")
        let k2 = key("item-2")

        // Path A: add() calls
        let indexA = BruteForceIndex()
        try await indexA.add(key: k1, vector: binaryPayload(e1))
        try await indexA.add(key: k2, vector: binaryPayload(e2))
        let hitsA = try await indexA.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 2,
            filter: nil
        )

        // Path B: build(from:) with a manually constructed array
        let storage = engramBytes(e1) + engramBytes(e2)
        let tombstones = [UInt64](repeating: 0, count: 1)
        let partitions = ResidentVectorArray.buildPartitions(keys: [k1, k2])
        let arr = ResidentVectorArray(
            kind: .binary, stride: 32, count: 2,
            storage: Data(storage), keys: [k1, k2],
            modelPartitions: partitions, tombstones: tombstones
        )
        let indexB = BruteForceIndex()
        await indexB.build(from: arr)
        let hitsB = try await indexB.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 2,
            filter: nil
        )

        #expect(hitsA.count == hitsB.count)
        for (a, b) in zip(hitsA, hitsB) {
            #expect(a.key == b.key)
            #expect(a.rawDistance == b.rawDistance)
        }
    }
}

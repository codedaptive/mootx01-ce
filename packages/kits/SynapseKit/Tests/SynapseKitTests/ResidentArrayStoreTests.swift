// ResidentArrayStoreTests.swift
//
// ResidentArrayStore: the .vec sidecar written, reopened and read back. Suite
// fixtures: ResidentArrayStoreTests+Fixtures.swift. Fixtures: SynapseKitTestSupport+IndexBruteForce.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

// MARK: - ResidentArrayStore suite

@Suite("ResidentArrayStore", .serialized, .scratchDirectory)
struct ResidentArrayStoreTests {
    // MARK: — Round-trip: write → mmap-reopen → identical top-k

    /// Core persistence test: write records to the
    /// sidecar, reopen via mmap load, rebuild the BruteForceIndex, then
    /// verify the top-k is identical to the pre-close result.
    @Test func writeThenMmapReopenProducesIdenticalTopK() async throws {
        let url = tmpURL()

        let e1 = Engram(blocks: 0,   0, 0, 0) // dist=0
        let e2 = Engram(blocks: 1,   0, 0, 0) // dist=1
        let e3 = Engram(blocks: 0xFF,0, 0, 0) // dist=8
        let records: [(VectorRecordKey, Engram)] = [
            (key("item-1"), e1),
            (key("item-2"), e2),
            (key("item-3"), e3),
        ]

        // --- Session 1: write ---
        let store1 = ResidentArrayStore(sidecarURL: url)
        for (k, e) in records {
            try await store1.append(key: k, bytes: engramBytes(e))
        }
        let snap1 = await store1.snapshot()
        let idx1 = BruteForceIndex()
        await idx1.build(from: snap1)
        let hitsBeforeClose = try await idx1.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 2,
            filter: nil
        )

        // --- Session 2: mmap-reopen ---
        let store2 = ResidentArrayStore(sidecarURL: url)
        try await store2.load()
        let snap2 = await store2.snapshot()
        let idx2 = BruteForceIndex()
        await idx2.build(from: snap2)
        let hitsAfterReopen = try await idx2.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 2,
            filter: nil
        )

        // Results must be bit-identical across the reopen.
        #expect(hitsBeforeClose.count == hitsAfterReopen.count)
        for (before, after) in zip(hitsBeforeClose, hitsAfterReopen) {
            #expect(before.key == after.key)
            #expect(before.rawDistance == after.rawDistance)
        }
    }

    // MARK: — Sidecar byte format round-trip

    /// parseSidecar(writeSidecar(array)) == array (byte-identical round-trip).
    @Test func sidecarFormatRoundTrip() throws {
        let e1 = Engram(blocks: 0xDEAD_BEEF_CAFE_BABE, 0x0123_4567_89AB_CDEF,
                        0xFFFF_0000_FFFF_0000, 0x0000_FFFF_0000_FFFF)
        let e2 = Engram(blocks: 0, 1, 2, 3)
        let k1 = VectorRecordKey(itemID: "item-alpha", vectorIndex: 0,
                                 modelID: "model-test", modelVersion: "v1")
        let k2 = VectorRecordKey(itemID: "item-beta",  vectorIndex: 1,
                                 modelID: "model-test", modelVersion: "v1")

        let tombstones = [UInt64](repeating: 0, count: 1)
        let partitions = ResidentVectorArray.buildPartitions(keys: [k1, k2])
        let original = ResidentVectorArray(
            kind: .binary, stride: 32, count: 2,
            storage: Data(engramBytes(e1) + engramBytes(e2)),
            keys: [k1, k2], modelPartitions: partitions, tombstones: tombstones
        )

        // Encode to Data then parse back.
        var data = Data()
        // Use the internal static methods to test the codec directly.
        let url = scratchURL("rnd-trip", "vec")
        try ResidentArrayStore.writeSidecar(original, generations: [:], to: url)
        let parsed = try ResidentArrayStore.readSidecar(from: url).0
        _ = data // keep data accessible for debugging if needed

        // Structural equality.
        #expect(parsed.kind == original.kind)
        #expect(parsed.stride == original.stride)
        #expect(parsed.count == original.count)
        #expect(parsed.storage == original.storage)
        #expect(parsed.tombstones == original.tombstones)
        #expect(parsed.keys == original.keys)
        // Partitions rebuilt from keys; compare modelID+range.
        #expect(parsed.modelPartitions.count == original.modelPartitions.count)
        for (p, o) in zip(parsed.modelPartitions, original.modelPartitions) {
            #expect(p.modelID == o.modelID)
            #expect(p.range == o.range)
        }
    }
}

// ResidentArrayStoreTests+RebuildAndDecode.swift
//
// ResidentArrayStore rebuild and reopen, heap path == mmap path, and a bad magic.
// The suite: ResidentArrayStoreTests.swift. Fixtures: SynapseKitTestSupport+IndexBruteForce.swift and SynapseKitTestSupport+IndexKeys.swift.

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension ResidentArrayStoreTests {
    // MARK: — rebuild(from:generations:) → reopen

    /// rebuild(from:generations:) then reopen produces identical results.
    @Test func rebuildFromRecsAndReopenMatch() async throws {
        let url = tmpURL()

        let records: [(key: VectorRecordKey, bytes: [UInt8])] = [
            (key: key("item-b"), bytes: engramBytes(Engram(blocks: 3, 0, 0, 0))),
            (key: key("item-a"), bytes: engramBytes(Engram(blocks: 1, 0, 0, 0))),
        ]
        // rebuild expects sorted input.
        let sorted = records.sorted { $0.key < $1.key }

        let store1 = ResidentArrayStore(sidecarURL: url)
        try await store1.rebuild(from: sorted, generations: [:])
        let snap1 = await store1.snapshot()
        let idx1 = BruteForceIndex()
        await idx1.build(from: snap1)
        let hits1 = try await idx1.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 2,
            filter: nil
        )

        let store2 = ResidentArrayStore(sidecarURL: url)
        try await store2.load()
        let snap2 = await store2.snapshot()
        let idx2 = BruteForceIndex()
        await idx2.build(from: snap2)
        let hits2 = try await idx2.search(
            probe: binaryPayload(zeroEngram),
            metric: .hamming,
            k: 2,
            filter: nil
        )

        #expect(hits1.count == hits2.count)
        for (a, b) in zip(hits1, hits2) {
            #expect(a.key == b.key)
            #expect(a.rawDistance == b.rawDistance)
        }
    }

    // MARK: — Heap path equals mmap path

    /// parseSidecar (used by both mmap and heap paths) produces the same
    /// array as what was written by writeSidecar. This gates §4.3:
    /// "mmap path and heap-fallback path produce bit-identical results."
    @Test func heapPathEqualsMmapPath() throws {
        // Write a sidecar and parse it twice: once via readSidecar (mmap),
        // once via reading the raw bytes (heap copy of same data).
        let url = scratchURL("heap-vs-mmap", "vec")

        let e = Engram(blocks: 0xABCD_EF01_2345_6789, 0, 0, 0)
        let k = VectorRecordKey(itemID: "item-x", vectorIndex: 0,
                                modelID: "m1", modelVersion: "v2")
        let arr = ResidentVectorArray(
            kind: .binary, stride: 32, count: 1,
            storage: Data(engramBytes(e)),
            keys: [k],
            modelPartitions: [ModelPartitionEntry(modelID: "m1", range: 0..<1)],
            tombstones: [0]
        )
        try ResidentArrayStore.writeSidecar(arr, generations: [:], to: url)

        // mmap path
        let viaMap = try ResidentArrayStore.readSidecar(from: url).0
        // heap path: load the raw data without mmap option
        let rawData = try Data(contentsOf: url)
        let viaHeap = try ResidentArrayStore.parseSidecar(rawData).0

        #expect(viaMap.storage == viaHeap.storage)
        #expect(viaMap.keys == viaHeap.keys)
        #expect(viaMap.tombstones == viaHeap.tombstones)
        #expect(viaMap.count == viaHeap.count)
    }

    // MARK: — Bad magic returns decodingFailure

    /// An invalid magic byte triggers a decodingFailure, not a crash.
    @Test func badMagicThrowsDecodingFailure() {
        var bad = Data(kVecMagic)
        bad[0] = 0x00 // corrupt magic
        bad.appendLE16(kVecVersion)
        bad.append(VectorKind.binary.rawValue)
        bad.appendLE32(32)
        bad.appendLE32(0)  // count = 0
        bad.appendLE32(0)  // live_count = 0
        bad.appendLE32(0)  // generation_count = 0
        bad.appendLE32(0)  // tombstone_words = 0
        do {
            _ = try ResidentArrayStore.parseSidecar(bad)
            Issue.record("Expected decodingFailure for bad magic")
        } catch SynapseKitError.decodingFailure { /* expected */ }
          catch { Issue.record("Wrong error type: \(error)") }
    }
}

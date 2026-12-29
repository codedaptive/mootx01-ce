// BatchedVectorWriteTests.swift
//
// Two properties of the write-behind vector path:
//   1. `addVectors` writes the same rows and resident state as one
//      `addVector` per element.
//   2. Appending to a resident array nobody else references does not copy
//      its buffers or its key index.
//
// This file declares the suite and its first two cases. Appends while the index serves:
// +AppendWhileServing; batches and a loaded sidecar: +BatchesAndLoadedSidecar; helpers: +Fixtures.

import Testing
import EngramLib
import PersistenceKit
import Foundation
@testable import SynapseKit

@Suite("BatchedVectorWrite", .serialized, .scratchDirectory)
struct BatchedVectorWriteTests {
    /// A batch of N fingerprints written with one `addVectors` call leaves the
    /// same resident array and the same search results as N `addVector` calls,
    /// including a re-write of an existing item and a repeated item in the batch.
    @Test func addVectorsMatchesSequentialAddVector() async throws {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let seqStorage = try makeScratchStorage()
        try await seqStorage.open(schema: VectorStore.schemaDeclaration)
        let sequential = VectorStore(storage: seqStorage, sidecarURL: scratchSidecar())
        let batStorage = try makeScratchStorage()
        try await batStorage.open(schema: VectorStore.schemaDeclaration)
        let batched = VectorStore(storage: batStorage, sidecarURL: scratchSidecar())

        // Seed both with the same first generation.
        let first = (0..<30).map { (itemID: "item-\($0)", engram: engram(UInt64($0 + 1))) }
        for e in first {
            try await sequential.addVector(
                itemID: e.itemID, engram: e.engram, modelID: "m", modelVersion: "1", filedAt: now)
        }
        try await batched.addVectors(first, modelID: "m", modelVersion: "1", filedAt: now)

        // Second batch: replaces item-3 and item-4, adds new items, and
        // repeats item-40 (the last engram must win).
        var second = [(itemID: "item-3", engram: engram(900)), (itemID: "item-4", engram: engram(901))]
        second += (30..<40).map { (itemID: "item-\($0)", engram: engram(UInt64($0 + 1))) }
        second += [(itemID: "item-40", engram: engram(1000)), (itemID: "item-40", engram: engram(1001))]
        for e in second {
            try await sequential.addVector(
                itemID: e.itemID, engram: e.engram, modelID: "m", modelVersion: "1", filedAt: now)
        }
        try await batched.addVectors(second, modelID: "m", modelVersion: "1", filedAt: now)

        let a = await sequential.snapshotForTesting()
        let b = await batched.snapshotForTesting()
        #expect(a.liveCount == b.liveCount)
        // Slot layout may differ (a repeated item in a batch never takes a
        // slot of its own), so compare the live key -> bytes content.
        func live(_ arr: ResidentVectorArray) -> [VectorRecordKey: Data] {
            var out: [VectorRecordKey: Data] = [:]
            let stride = Int(arr.stride)
            for i in 0..<Int(arr.count) where !arr.isTombstoned(i) {
                out[arr.keys[i]] = arr.storage.subdata(in: (i * stride)..<((i + 1) * stride))
            }
            return out
        }
        #expect(live(a) == live(b))
        for probe in [1, 3, 4, 17, 40, 900, 1001] {
            let x = try await sequential.findNearest(probe: engram(UInt64(probe)), modelID: "m", limit: 5)
            let y = try await batched.findNearest(probe: engram(UInt64(probe)), modelID: "m", limit: 5)
            #expect(x.map { "\($0.itemID):\($0.distance)" } == y.map { "\($0.itemID):\($0.distance)" },
                    "probe \(probe)")
        }
    }

    /// Appending K single records to a resident array of N, with the key
    /// index built by a prior keyed tombstone, copies none of the array's
    /// buffers nor the key index.
    @Test func appendingToResidentArrayDoesNotCopyIt() async throws {
        let store = ResidentArrayStore(sidecarURL: scratchSidecar())
        let stride = 32
        let seed = (0..<4_000).map { (key: key($0), bytes: [UInt8](repeating: UInt8($0 & 0xFF), count: stride)) }
        try await store.appendBatchDeferred(records: seed)
        // Builds the key index, which the appends below must maintain in place.
        await store.tombstoneDeferred(keys: [key(5)])

        for i in 4_000..<4_200 {
            try await store.appendBatchDeferred(
                records: [(key: key(i), bytes: [UInt8](repeating: 7, count: stride))])
        }
        #expect(await store.deferredAppendCopyCountForTesting() == 0)
        let snap = await store.snapshot()
        #expect(snap.count == 4_200)
        // The index stayed correct: tombstoning an appended key hits its slot.
        await store.tombstoneDeferred(keys: [key(4_100)])
        let after = await store.snapshot()
        #expect(after.isTombstoned(4_100))
    }
}

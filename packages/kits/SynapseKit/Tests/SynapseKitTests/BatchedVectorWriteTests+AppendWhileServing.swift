// BatchedVectorWriteTests+AppendWhileServing.swift
//
// BatchedVectorWriteTests: one resident append without a sidecar rewrite, no copy while the index
// serves the array, and a consistent array for a search during an append. The suite:
// BatchedVectorWriteTests.swift; its helpers: BatchedVectorWriteTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import Foundation
@testable import SynapseKit

extension BatchedVectorWriteTests {
    /// `addVectors` appends a batch to the resident array as one write: the
    /// sidecar is dirty-marked, not rewritten, and the array holds every row.
    @Test func addVectorsWritesOneResidentAppendWithoutSidecarRewrite() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: scratchSidecar())
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let items = (0..<64).map { (itemID: "item-\($0)", engram: engram(UInt64($0 + 1))) }
        try await store.addVectors(items, modelID: "m", modelVersion: "1", filedAt: now)
        let writesAfterFirst = await store.sidecarWriteCount
        try await store.addVectors(
            (64..<128).map { (itemID: "item-\($0)", engram: engram(UInt64($0 + 1))) },
            modelID: "m", modelVersion: "1", filedAt: now)
        #expect(await store.sidecarWriteCount == writesAfterFirst)
        #expect(await store.snapshotForTesting().liveCount == 128)
    }

    /// Appending to a resident array while a `BruteForceIndex` serves it
    /// copies none of the array's buffers: the index follows the store's
    /// cell instead of holding a second reference, and what it serves is
    /// the appended array.
    @Test func appendingWhileTheIndexServesTheArrayDoesNotCopyIt() async throws {
        let store = ResidentArrayStore(sidecarURL: scratchSidecar())
        let index = BruteForceIndex()
        let stride = 32
        let seed = (0..<4_000).map { (key: key($0), bytes: [UInt8](repeating: UInt8($0 & 0xFF), count: stride)) }
        // The index first holds its own snapshot (an earlier build), as it
        // does after the store's first load or rebuild.
        try await store.appendBatchDeferred(records: seed)
        await index.build(from: await store.snapshot())

        await index.follow(store.residentCell)
        for i in 4_000..<4_100 {
            try await store.appendBatchDeferred(
                records: [(key: key(i), bytes: [UInt8](repeating: 7, count: stride))])
        }
        #expect(await store.deferredAppendCopyCountForTesting() == 0)
        let served = await index.currentSnapshot()
        #expect(served.count == 4_100)
        #expect(served.keys[4_099] == key(4_099))
    }

    /// Searches that overlap appends each see one consistent array: the seed
    /// vectors are always present with exact distances, and no search sees
    /// a count that is not a whole number of appended batches.
    // slow: three tasks each run 40 searches over 2,000 seed rows while another
    // appends 60 ten-row batches. Smaller searches can lose the append overlap;
    // all corpus, batch and search counts stay to preserve this race's meaning.
    // ~29.4 s alone (serial run, 2026-11-05, debug build).
    @Test func searchDuringAppendSeesAConsistentArray() async throws {
        let store = ResidentArrayStore(sidecarURL: scratchSidecar())
        let index = BruteForceIndex()
        let stride = 32
        func bytes(_ seed: UInt64) -> [UInt8] {
            var out: [UInt8] = []
            for block in [seed, seed &* 3, seed &* 5, seed &* 7] {
                withUnsafeBytes(of: block.littleEndian) { out.append(contentsOf: $0) }
            }
            return out
        }
        let seedCount = 2_000
        try await store.appendBatchDeferred(
            records: (0..<seedCount).map { (key: key($0), bytes: bytes(UInt64($0 + 1))) })
        await index.follow(store.residentCell)

        let batchSize = 10
        let batches = 60
        let probe = VectorPayload(kind: .binary, dim: 256, bytes: bytes(1))
        try await withThrowingTaskGroup(of: Void.self) { group in
            group.addTask {
                for b in 0..<batches {
                    let first = seedCount + b * batchSize
                    try await store.appendBatchDeferred(
                        records: (first..<(first + batchSize)).map {
                            (key: self.key($0), bytes: bytes(UInt64($0 + 1)))
                        })
                }
            }
            for _ in 0..<3 {
                group.addTask {
                    for _ in 0..<40 {
                        let hits = try await index.search(
                            probe: probe, metric: .binary(.hamming), k: 5, filter: nil)
                        #expect(hits.count == 5)
                        #expect(hits.first?.key == self.key(0))
                        #expect(hits.first?.rawDistance == 0)
                        let served = await index.currentSnapshot()
                        #expect((Int(served.count) - seedCount) % batchSize == 0)
                        #expect(served.keys.count == Int(served.count))
                        #expect(served.storage.count == Int(served.count) * stride)
                    }
                }
            }
            try await group.waitForAll()
        }
        let final = await index.currentSnapshot()
        #expect(final.count == UInt32(seedCount + batches * batchSize))
    }
}

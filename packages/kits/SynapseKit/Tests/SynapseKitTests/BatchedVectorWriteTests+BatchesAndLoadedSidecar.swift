// BatchedVectorWriteTests+BatchesAndLoadedSidecar.swift
//
// BatchedVectorWriteTests: addVectors batches do not copy the resident array, and an append to a
// loaded sidecar leaves the mapping alone. The suite: BatchedVectorWriteTests.swift; its helpers:
// BatchedVectorWriteTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import Foundation
@testable import SynapseKit

extension BatchedVectorWriteTests {
    /// Repeated `addVectors` batches into a store whose resident index already
    /// serves searches never copy the resident array.
    @Test func addVectorsBatchesDoNotCopyTheResidentArray() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, sidecarURL: scratchSidecar())
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        try await store.addVectors(
            (0..<500).map { (itemID: "item-\($0)", engram: engram(UInt64($0 + 1))) },
            modelID: "m", modelVersion: "1", filedAt: now)
        // A search between batches, as the live encode lane has.
        _ = try await store.findNearest(probe: engram(3), modelID: "m", limit: 3)
        for b in 0..<20 {
            let first = 500 + b * 5
            try await store.addVectors(
                (first..<(first + 5)).map { (itemID: "item-\($0)", engram: engram(UInt64($0 + 1))) },
                modelID: "m", modelVersion: "1", filedAt: now)
            _ = try await store.findNearest(probe: engram(UInt64(first + 1)), modelID: "m", limit: 1)
        }
        #expect(await store.residentAppendCopyCount == 0)
        let hit = try await store.findNearest(probe: engram(600), modelID: "m", limit: 1)
        #expect(hit.first?.itemID == "item-599")
    }

    /// An append to a store hydrated from its sidecar must not write into the
    /// memory-mapped file: the first in-place append copies the mapped bytes
    /// to the heap, and the loaded rows survive it.
    @Test func appendingToALoadedSidecarLeavesTheMappingAlone() async throws {
        let url = scratchSidecar()
        let stride = 32
        let writer = ResidentArrayStore(sidecarURL: url)
        try await writer.appendBatch(
            records: (0..<20).map { (key: key($0), bytes: [UInt8](repeating: UInt8($0 + 1), count: stride)) })

        let reader = ResidentArrayStore(sidecarURL: url)
        try await reader.load()
        let index = BruteForceIndex()
        await index.follow(reader.residentCell)
        // Tombstoning reuses the mapped storage; the append after it must
        // still copy it first.
        await reader.tombstoneDeferred(keys: [key(2)])
        try await reader.appendBatchDeferred(
            records: (20..<25).map { (key: key($0), bytes: [UInt8](repeating: UInt8($0 + 1), count: stride)) })

        let snap = await reader.snapshot()
        #expect(snap.count == 25)
        #expect(snap.vectorBytes(at: 3) == [UInt8](repeating: 4, count: stride))
        #expect(snap.vectorBytes(at: 22) == [UInt8](repeating: 23, count: stride))
        #expect(snap.keys[24] == key(24))
        #expect(snap.isTombstoned(2))
        // The file on disk is untouched by the in-memory append.
        let onDisk = ResidentArrayStore(sidecarURL: url)
        try await onDisk.load()
        #expect(await onDisk.snapshot().count == 20)
    }
}

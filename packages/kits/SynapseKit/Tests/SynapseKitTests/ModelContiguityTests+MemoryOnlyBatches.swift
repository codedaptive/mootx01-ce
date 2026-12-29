// ModelContiguityTests+MemoryOnlyBatches.swift
//
// ModelContiguityTests: interleaved memory-only batches, deferred windows and back-pressure flushes
// keep one run per model. The suite: ModelContiguityTests.swift; its helpers:
// ModelContiguityTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension ModelContiguityTests {
    /// A memory-only store whose index is already built, fed batches that
    /// interleave three models by item: every merge regroups the array, so
    /// the run table stays at one run per model however many batches arrive.
    @Test func interleavedMemoryOnlyBatchesKeepOneRunPerModel() async throws {
        let store = VectorStore(storage: try await memoryStorage())
        // The first query builds the (empty) resident index, so each batch
        // below is merged into a built array.
        _ = try await store.findNearest(probe: Self.engram(0), modelID: Self.models[0], limit: 1)

        let items = 90
        for first in stride(from: 0, to: items, by: 30) {
            try await store.addPayloads(Self.interleavedInputs(first..<first + 30))
            let snap = await store.snapshotForTesting()
            #expect(snap.modelPartitions.count == Self.models.count,
                    "after the batch from item \(first): \(snap.modelPartitions.count) runs")
        }

        expectGroupedByModel(await store.snapshotForTesting(), items: items)
    }

    /// The same interleaved batches inside a deferred window. Their total is
    /// above the incremental publication limit, so the publish merges the
    /// whole window into the array in one pass; that merge lays the array out
    /// by model too.
    @Test func interleavedMemoryOnlyDeferredWindowKeepsOneRunPerModel() async throws {
        let store = VectorStore(storage: try await memoryStorage())

        let items = 90
        try await store.beginDeferredIndex()
        for first in stride(from: 0, to: items, by: 30) {
            try await store.addPayloads(Self.interleavedInputs(first..<first + 30))
        }
        try await store.publishResidentIndex()

        expectGroupedByModel(await store.snapshotForTesting(), items: items)
    }

    /// The deferred buffer's back-pressure flush merges mid-window; the array
    /// it leaves is laid out by model as well.
    @Test func interleavedMemoryOnlyBackPressureFlushKeepsOneRunPerModel() async throws {
        // Two batches of 90 records pass the 100-record limit, so the second
        // addPayloads flushes the buffer.
        let store = VectorStore(storage: try await memoryStorage(), deferredPendingLimit: 100)

        let items = 60
        try await store.beginDeferredIndex()
        for first in stride(from: 0, to: items, by: 30) {
            try await store.addPayloads(Self.interleavedInputs(first..<first + 30))
        }

        expectGroupedByModel(await store.snapshotForTesting(), items: items)
    }
}

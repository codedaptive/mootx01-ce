// ResidentModelLayoutTests+StoreLayout.swift
//
// ResidentModelLayoutTests: the store groups an appended batch by model, compaction regroups scattered
// runs, and scattering appends trigger compaction. The suite: ResidentModelLayoutTests.swift; its
// helpers: ResidentModelLayoutTests+Fixtures.swift.

import Testing
import EngramLib
import Foundation
@testable import SynapseKit

extension ResidentModelLayoutTests {
    // MARK: - The store's layout

    /// A batch whose records interleave models lands grouped by model, and
    /// batches that follow extend each model's run table without disturbing
    /// the slots already laid out.
    @Test func appendBatchGroupsTheBatchByModel() async throws {
        let path = scratchURL("vec-batch", "vec")
        let store = ResidentArrayStore(sidecarURL: path)
        var batch: [(key: VectorRecordKey, bytes: [UInt8])] = []
        for i in 0..<4 {
            for model in ["model-b", "model-a"] {
                batch.append((key: keyOf("item-\(i)", model), bytes: engramBytes(UInt64(i))))
            }
        }
        try await store.appendBatch(records: batch)
        let snap = await store.snapshot()
        #expect(snap.keys.map(\.modelID) == [
            "model-a", "model-a", "model-a", "model-a", "model-b", "model-b", "model-b", "model-b",
        ], "models in model_id order, each model's records in input order")
        #expect(Array(snap.keys.map(\.itemID)[..<4]) == ["item-0", "item-1", "item-2", "item-3"],
                "within a model the batch's own order holds")
        #expect(snap.modelPartitions == ResidentVectorArray.buildPartitions(keys: snap.keys))
        #expect(snap.modelScanSlotCount(for: "model-a") == 4)
        #expect(snap.modelScanSlotCount(for: "model-b") == 4)

        // The file written by the batch reads back with the same layout.
        let reopened = ResidentArrayStore(sidecarURL: path)
        try await reopened.load()
        let again = await reopened.snapshot()
        #expect(again.keys == snap.keys)
        #expect(again.modelPartitions == snap.modelPartitions)
    }

    /// `compact` drops tombstones and regroups every model into one run, in
    /// (model_id, key) order, even when no slot was tombstoned.
    @Test func compactRegroupsScatteredRunsByModel() async throws {
        let store = ResidentArrayStore(sidecarURL: scratchURL("vec-compact", "vec"))
        // Single appends alternate models: every append opens a new run.
        for i in 0..<6 {
            let model = i % 2 == 0 ? "model-b" : "model-a"
            try await store.append(key: keyOf("item-\(i)", model), bytes: engramBytes(UInt64(i)))
        }
        #expect(await store.snapshot().modelPartitions.count == 6)

        try await store.compact()
        let snap = await store.snapshot()
        #expect(snap.count == 6)
        #expect(snap.keys.map(\.modelID) == [
            "model-a", "model-a", "model-a", "model-b", "model-b", "model-b",
        ])
        #expect(snap.modelPartitions.count == 2, "one run per model after compaction")
        #expect(snap.modelPartitions == ResidentVectorArray.buildPartitions(keys: snap.keys))
    }

    /// A store whose models' runs scatter past the fragmentation bound compacts
    /// itself: single appends alternating two models make one run per append,
    /// and the append that passes the bound regroups the array.
    @Test func appendsThatScatterTheRunsTriggerCompaction() async throws {
        let store = ResidentArrayStore(sidecarURL: scratchURL("vec-scatter", "vec"))
        let appends = 200
        for i in 0..<appends {
            let model = i % 2 == 0 ? "model-b" : "model-a"
            try await store.append(
                key: keyOf(String(format: "item-%04d", i), model), bytes: engramBytes(UInt64(i)))
        }
        let snap = await store.snapshot()
        #expect(Int(snap.count) == appends, "compaction keeps every live record")
        #expect(snap.modelPartitions.count < appends / 2,
                "\(snap.modelPartitions.count) runs for \(appends) alternating appends: compaction must have regrouped")
        #expect(!snap.isFragmented)
        #expect(snap.modelPartitions == ResidentVectorArray.buildPartitions(keys: snap.keys))
    }
}

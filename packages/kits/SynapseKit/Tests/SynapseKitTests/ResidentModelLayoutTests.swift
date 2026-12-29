// ResidentModelLayoutTests.swift
//
// The resident array's model-major layout and its run table, below the
// store: how the run table is built and extended, how a model's runs are read,
// what compaction and batch appends do to the slot order, when the table
// counts as fragmented, and how the `.vec` reader treats an earlier format
// version and a partition index that is not the keys' run table.
//
// Whether a model-scoped scan over a whole `VectorStore` touches only its own
// slots, and the rebuild of an old-format sidecar at open, are in
// ModelContiguityTests.swift.
//
// The Rust twins are the `tests` modules of rust/src/engine/resident.rs and
// rust/src/engine/resident_store.rs; test names correspond (R-14).
//
// This file declares the suite and the run-table cases. The .vec reader: +VecReader; the store's
// layout: +StoreLayout; helpers: +Fixtures.

import Testing
import EngramLib
import Foundation
@testable import SynapseKit

@Suite("ResidentModelLayout", .serialized, .scratchDirectory)
struct ResidentModelLayoutTests {
    // MARK: - The run table

    @Test func buildPartitionsCoalescesNeighboursOfOneModel() {
        let keys = keysOf([("a", "m1"), ("b", "m1"), ("c", "m2"), ("d", "m1"), ("e", "m1")])
        #expect(ResidentVectorArray.buildPartitions(keys: keys) == [
            ModelPartitionEntry(modelID: "m1", range: 0..<2),
            ModelPartitionEntry(modelID: "m2", range: 2..<3),
            ModelPartitionEntry(modelID: "m1", range: 3..<5),
        ])
        #expect(ResidentVectorArray.buildPartitions(keys: []).isEmpty)
    }

    /// Extending the table for appended slots gives the table a rebuild gives,
    /// whether the appended slots continue the last run or open new ones.
    @Test func extendPartitionsEqualsBuildPartitions() {
        let keys = keysOf([
            ("a", "m1"), ("b", "m1"), ("c", "m2"), ("d", "m2"), ("e", "m1"), ("f", "m3"), ("g", "m3"),
        ])
        for start in 0...keys.count {
            var runs = ResidentVectorArray.buildPartitions(keys: Array(keys[..<start]))
            ResidentVectorArray.extendPartitions(&runs, keys: keys, from: start)
            #expect(runs == ResidentVectorArray.buildPartitions(keys: keys), "extended from \(start)")
        }
    }

    /// A model's runs are its slots, in slot order, and nothing else.
    @Test func modelRunsCoverExactlyTheModelsSlots() {
        let arr = arrayOf(keysOf([
            ("a", "m1"), ("b", "m1"), ("c", "m2"), ("d", "m1"), ("e", "m3"), ("f", "m3"),
        ]))
        #expect(arr.modelRuns(for: "m1") == [0..<2, 3..<4])
        #expect(arr.modelRuns(for: "m2") == [2..<3])
        #expect(arr.modelRuns(for: "m3") == [4..<6])
        #expect(arr.modelRuns(for: "absent").isEmpty)
        #expect(arr.modelScanSlotCount(for: "m1") == 3)
        #expect(arr.modelScanSlotCount(for: "absent") == 0)
        let total = ["m1", "m2", "m3"].map { arr.modelScanSlotCount(for: $0) }.reduce(0, +)
        #expect(total == Int(arr.count), "no slot is in two models' scans")
    }

    /// The model order is stable: equal models keep their relative order.
    @Test func modelMajorOrderIsStableByModel() {
        let items = ["b1", "a1", "b2", "a2", "c1", "a3"]
        let order = modelMajorOrder(items) { String($0.prefix(1)) }
        #expect(order.map { items[$0] } == ["a1", "a2", "a3", "b1", "b2", "c1"])
    }

    /// Model IDs order by UTF-8 bytes, the order the Rust port uses, not by
    /// Swift's canonical-equivalence String order: U+212B (ANGSTROM SIGN)
    /// normalises to U+00C5, which Swift sorts before U+00D0, while its UTF-8
    /// bytes (E2 84 AB) sort after U+00D0's (C3 90).
    @Test func modelMajorOrderComparesModelIDsByUTF8Bytes() {
        #expect("\u{212B}" < "\u{d0}", "Swift's own String order puts the angstrom sign first")
        let items = ["\u{212B}", "\u{d0}"]
        let order = modelMajorOrder(items) { $0 }
        #expect(order.map { items[$0] } == ["\u{d0}", "\u{212B}"])
    }

    /// Compaction drops tombstoned slots and groups the rest: one run per
    /// model, keys ordered within the model, tombstones clear.
    @Test func compactedGroupsLiveSlotsByModel() {
        let source = arrayOf(keysOf([
            ("a", "m2"), ("a", "m1"), ("b", "m2"), ("b", "m1"), ("c", "m2"), ("c", "m1"),
        ]))
        var tombstones = source.tombstones
        tombstones[0] |= 1 << 2 // ("b", "m2")
        let arr = ResidentVectorArray(
            kind: source.kind, stride: source.stride, count: source.count,
            storage: source.storage, keys: source.keys,
            modelPartitions: source.modelPartitions, tombstones: tombstones)

        let packed = arr.compacted()
        #expect(packed.count == 5)
        #expect(packed.liveCount == 5)
        let slots = packed.keys.map { "\($0.itemID)/\($0.modelID)" }
        #expect(slots == ["a/m1", "b/m1", "c/m1", "a/m2", "c/m2"])
        #expect(packed.modelPartitions.count == 2)
        // Slot bytes travelled with their keys (slot i of `arr` was filled with byte i).
        #expect(packed.vectorBytes(at: 0) == [UInt8](repeating: 1, count: 32))
        #expect(packed.vectorBytes(at: 3) == [UInt8](repeating: 0, count: 32))
        #expect(packed.vectorBytes(at: 4) == [UInt8](repeating: 4, count: 32))
    }

    /// Fragmentation needs both many runs and a high run density.
    @Test func isFragmentedNeedsManyRunsAndADenseRunTable() {
        // Alternating models: one run per slot.
        func alternating(_ n: Int) -> ResidentVectorArray {
            arrayOf((0..<n).map { keyOf("i\($0)", $0 % 2 == 0 ? "m1" : "m2") })
        }
        #expect(!alternating(kModelRunFloor).isFragmented, "at the floor")
        #expect(alternating(kModelRunFloor + 1).isFragmented, "above the floor and dense")
        // The same run count in a large array is not dense enough to matter.
        var sparseKeys: [VectorRecordKey] = []
        for i in 0..<(kModelRunFloor + 1) * kModelRunSlotsPerRun * 4 {
            let model = (i < (kModelRunFloor + 1) * 2 && i % 2 == 1) ? "m2" : "m1"
            sparseKeys.append(keyOf("i\(i)", model))
        }
        let sparse = arrayOf(sparseKeys)
        #expect(sparse.modelPartitions.count > kModelRunFloor)
        #expect(!sparse.isFragmented)
    }
}

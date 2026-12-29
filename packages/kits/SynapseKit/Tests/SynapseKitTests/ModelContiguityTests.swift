// ModelContiguityTests.swift
//
// Model-scoped scans of the resident binary lane.
//
// Item ids sort first in a record key, so records filed by item interleave
// across models (`item-0` of A, B, C, then `item-1` of A, B, C). The resident
// array lays each model's slots out together, so a scan scoped to one model
// visits that model's slots and no others. `modelScanSlotCount(for:)` is the
// count of slots such a scan visits; these tests pin it to the model's own
// slot count with two or more models interleaved. They also pin the `.vec`
// format change that carries the layout: a sidecar written in the earlier
// interleaved layout is rebuilt from the table on open.
//
// The Rust twin is rust/tests/model_contiguity_tests/; test names
// correspond (R-14).
//
// This file declares the suite, its constants and the model-scoped scan cases. Memory-only batches:
// +MemoryOnlyBatches; the old-format sidecar and alternating single adds: +SidecarAndSingleAdds;
// helpers: +Fixtures.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

@Suite("ModelContiguity", .serialized, .scratchDirectory)
struct ModelContiguityTests {
    static let filedAt = Date(timeIntervalSince1970: 1_700_000_000)

    static let models = ["model-a", "model-b", "model-c"]

    /// With a sidecar, three models filed in batches that interleave by item:
    /// a scan scoped to a model visits exactly that model's slots.
    @Test func modelScopedScanTouchesOnlyItsOwnSlots() async throws {
        let storage = try await sqliteStorage()
        let store = VectorStore(storage: storage, sidecarURL: scratchURL("contiguity", "vec"))

        let items = 90
        for first in stride(from: 0, to: items, by: 30) {
            try await store.addPayloads(Self.interleavedInputs(first..<first + 30))
        }
        // The first query builds the resident index.
        _ = try await store.findNearest(probe: Self.engram(0), modelID: Self.models[0], limit: 1)

        let snap = await store.snapshotForTesting()
        #expect(Int(snap.count) == items * Self.models.count)
        for model in Self.models {
            #expect(ownSlots(snap, model) == items)
            #expect(snap.modelScanSlotCount(for: model) == items,
                    "a scan scoped to \(model) must visit its \(items) slots, not the interleaved span")
            #expect(scanVisitsOnly(snap, model), "every slot scanned for \(model) holds \(model)")
        }
        #expect(snap.modelScanSlotCount(for: "model-absent") == 0)
    }

    /// Without a sidecar the resident array is built from the table and merged
    /// batch by batch; the layout guarantee is the same. The merge drops the
    /// slots a batch replaces, so the array holds exactly the live records
    /// (the first batch is filed in the table before the index is built, and
    /// the merge replaces its own rows).
    @Test func modelScopedScanTouchesOnlyItsOwnSlotsWithoutSidecar() async throws {
        let store = VectorStore(storage: try await memoryStorage())

        let items = 90
        for first in stride(from: 0, to: items, by: 30) {
            try await store.addPayloads(Self.interleavedInputs(first..<first + 30))
        }
        _ = try await store.findNearest(probe: Self.engram(0), modelID: Self.models[0], limit: 1)

        let snap = await store.snapshotForTesting()
        #expect(Int(snap.count) == items * Self.models.count)
        for model in Self.models {
            #expect(snap.modelScanSlotCount(for: model) == items,
                    "a scan scoped to \(model) must visit its \(items) slots, not the interleaved span")
            #expect(scanVisitsOnly(snap, model), "every slot scanned for \(model) holds \(model)")
        }
    }
}

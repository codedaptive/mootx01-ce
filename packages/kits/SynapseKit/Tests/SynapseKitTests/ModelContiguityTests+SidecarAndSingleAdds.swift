// ModelContiguityTests+SidecarAndSingleAdds.swift
//
// ModelContiguityTests: an old-format sidecar is rebuilt from the table on open, and alternating
// single adds do not scatter a model-scoped scan. The suite: ModelContiguityTests.swift; its helpers:
// ModelContiguityTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension ModelContiguityTests {
    /// A sidecar written in the earlier layout (format 0x0003, models
    /// interleaved in key order) is stale by its version alone. The store
    /// rebuilds it from the table on open, with no upgrade step, and the next
    /// open accepts the rebuilt file.
    @Test func oldFormatSidecarIsRebuiltFromTheTableOnOpen() async throws {
        let storage = try await sqliteStorage()
        let sidecar = scratchURL("contiguity", "vec")
        let items = 30

        do {
            let store = VectorStore(storage: storage, sidecarURL: sidecar)
            try await store.addPayloads(Self.interleavedInputs(0..<items))
            _ = try await store.findNearest(
                probe: Self.engram(0), modelID: Self.models[0], limit: 1)
            try await store.flush()
        }

        // The version field is the two bytes after the 4-byte magic.
        var bytes = try Data(contentsOf: sidecar)
        let versionRange = kVecMagic.count..<(kVecMagic.count + 2)
        var current = Data()
        current.appendLE16(kVecVersion)
        #expect(Data(bytes[versionRange]) == current, "the file carries the current format version")
        var oldVersion = Data()
        oldVersion.appendLE16(0x0003)
        bytes.replaceSubrange(versionRange, with: oldVersion)
        try bytes.write(to: sidecar)

        do {
            let store = VectorStore(storage: storage, sidecarURL: sidecar)
            let hits = try await store.findNearest(
                probe: Self.engram(0), modelID: Self.models[0], limit: 3)
            #expect(hits.count == 3, "the rebuilt index serves the table's rows")
            #expect(await store.sidecarRebuildCount == 1,
                    "the old-format sidecar was rebuilt once")
            let snap = await store.snapshotForTesting()
            #expect(Int(snap.count) == items * Self.models.count)
            for model in Self.models {
                #expect(snap.modelScanSlotCount(for: model) == items)
                #expect(scanVisitsOnly(snap, model))
            }
        }

        let store = VectorStore(storage: storage, sidecarURL: sidecar)
        _ = try await store.findNearest(probe: Self.engram(0), modelID: Self.models[0], limit: 3)
        #expect(await store.sidecarRebuildCount == 0, "the rebuilt sidecar is current")
    }

    /// Single-record adds that alternate models open a run each. The store
    /// regroups the array when the runs scatter, so a model-scoped scan still
    /// visits only its own slots and walks a bounded number of runs.
    @Test func alternatingSingleAddsDoNotScatterAModelScopedScan() async throws {
        let storage = try await sqliteStorage()
        let store = VectorStore(storage: storage, sidecarURL: scratchURL("contiguity", "vec"))

        // 100 alternating adds open 100 runs unless the store regroups: past
        // the 64-run floor, so `isFragmented` below fails on a store that
        // never regroups. Each add is a table and sidecar write, so more adds
        // only cost time.
        let adds = 100
        for i in 0..<adds {
            // One record per add, alternating between two models.
            let one = Self.interleavedInputs(i..<i + 1).filter { $0.modelID == Self.models[i % 2] }
            try await store.addPayloads(one)
        }
        _ = try await store.findNearest(probe: Self.engram(0), modelID: Self.models[0], limit: 1)

        let snap = await store.snapshotForTesting()
        #expect(Int(snap.count) == adds)
        #expect(!snap.isFragmented, "\(snap.modelPartitions.count) runs for \(snap.count) slots")
        for model in Self.models[..<2] {
            #expect(snap.modelScanSlotCount(for: model) == ownSlots(snap, model))
            #expect(scanVisitsOnly(snap, model))
        }
        #expect(snap.modelScanSlotCount(for: Self.models[2]) == 0)
    }
}

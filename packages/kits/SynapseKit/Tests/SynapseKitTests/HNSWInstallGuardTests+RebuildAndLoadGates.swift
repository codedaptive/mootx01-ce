// HNSWInstallGuardTests+RebuildAndLoadGates.swift
//
// Gates 1 to 4: a write or delete between a rebuild's or load's table read and
// its install, and a load that must not replace a newer graph. The suite: HNSWInstallGuardTests.swift.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWInstallGuardTests {
    // MARK: - Gate 1: write interleaved into a rebuild

    @Test("Gate 1: a write between a rebuild's table read and its install is served by the installed graph")
    func rebuildKeepsInterleavedWrite() async throws {
        let (storage, store, _) = try await seed()
        let x = freshVector()
        await store._armHNSWInstallInterleave(at: .rebuild) { s in
            try await s.addPayload(
                itemID: "written-during-rebuild", vectorIndex: 0, payload: VectorPayload(floats: x),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        }
        try await store.rebuildHNSWIndex(for: Self.modelID)

        let hits = try await store.findNearestFloat(probe: x, modelID: Self.modelID, limit: 5)
        #expect(hits.first?.itemID == "written-during-rebuild",
            "the write committed before the install must be the top hit of its own vector; got \(hits.map(\.itemID))")
        try await expectServedFromGraph(store, "gate 1")
        await storage.close()
    }

    // MARK: - Gate 2: write interleaved into a load

    @Test("Gate 2: a write between a load's table read and its install is served by the installed graph")
    func loadKeepsInterleavedWrite() async throws {
        let (storage, store, vectors) = try await seed()
        let buildsBefore = await store.hnswBuildCount[Self.modelID] ?? 0
        // Drop the resident graph; the next cosine query loads the persisted topology.
        await store.evictFloatIndices()
        let x = freshVector()
        await store._armHNSWInstallInterleave(at: .load) { s in
            try await s.addPayload(
                itemID: "written-during-load", vectorIndex: 0, payload: VectorPayload(floats: x),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        }
        // The first query runs the load and its interleaved write.
        _ = try await store.findNearestFloat(
            probe: vectors["item-0"]!, modelID: Self.modelID, limit: 5)

        let hits = try await store.findNearestFloat(probe: x, modelID: Self.modelID, limit: 5)
        #expect(hits.first?.itemID == "written-during-load",
            "the write committed before the install must be the top hit of its own vector; got \(hits.map(\.itemID))")
        try await expectServedFromGraph(store, "gate 2")
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == buildsBefore,
            "gate 2: the graph must come from a load, never a rebuild")
        await storage.close()
    }

    // MARK: - Gate 3: delete interleaved into a rebuild or a load

    @Test("Gate 3a: a delete between a rebuild's table read and its install is not served by the HNSW path")
    func rebuildDropsInterleavedDelete() async throws {
        let (storage, store, vectors) = try await seed()
        let deleted = "item-7"
        await store._armHNSWInstallInterleave(at: .rebuild) { s in
            try await s.deleteVector(itemID: deleted, modelID: Self.modelID)
        }
        try await store.rebuildHNSWIndex(for: Self.modelID)

        let hits = try await store.findNearestFloat(
            probe: vectors[deleted]!, modelID: Self.modelID, limit: Self.count)
        #expect(!hits.isEmpty, "gate 3a: the live rows must still answer")
        #expect(!hits.contains { $0.itemID == deleted },
            "the row deleted before the install must not be served; got \(hits.map(\.itemID))")
        try await expectServedFromGraph(store, "gate 3a")
        await storage.close()
    }

    @Test("Gate 3b: a delete between a load's table read and its install is not served by the HNSW path")
    func loadDropsInterleavedDelete() async throws {
        let (storage, store, vectors) = try await seed()
        let deleted = "item-7"
        await store.evictFloatIndices()
        await store._armHNSWInstallInterleave(at: .load) { s in
            try await s.deleteVector(itemID: deleted, modelID: Self.modelID)
        }
        // The first query runs the load and its interleaved delete.
        _ = try await store.findNearestFloat(
            probe: vectors["item-0"]!, modelID: Self.modelID, limit: 5)

        let hits = try await store.findNearestFloat(
            probe: vectors[deleted]!, modelID: Self.modelID, limit: Self.count)
        #expect(!hits.isEmpty, "gate 3b: the live rows must still answer")
        #expect(!hits.contains { $0.itemID == deleted },
            "the row deleted before the install must not be served; got \(hits.map(\.itemID))")
        try await expectServedFromGraph(store, "gate 3b")
        await storage.close()
    }

    // MARK: - Gate 4: a load never replaces a newer graph

    @Test("Gate 4: a load does not replace a graph a rebuild installed while the load was reading")
    func loadDoesNotReplaceNewerGraph() async throws {
        let (storage, store, vectors) = try await seed()
        // The persisted topology still holds item-7 after the delete; a load
        // re-creates it as a placeholder node, so the load's graph has one
        // node more than a rebuild over the live rows.
        try await store.deleteVector(itemID: "item-7", modelID: Self.modelID)
        await store._armHNSWInstallInterleave(at: .load) { s in
            try await s.rebuildHNSWIndex(for: Self.modelID)
        }
        _ = try await store.findNearestFloat(
            probe: vectors["item-0"]!, modelID: Self.modelID, limit: 5)

        let counts = await store.hnswResidentNodeCounts(for: Self.modelID)
        #expect(counts?.total == Self.count - 1 && counts?.live == Self.count - 1,
            "the rebuild's graph (19 nodes, all live) must stay resident, not the load's (20 nodes, one placeholder); got \(String(describing: counts))")
        await storage.close()
    }
}

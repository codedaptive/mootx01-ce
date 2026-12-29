// HNSWInstallGuardTests+ShadowAndExactGates.swift
//
// Gate 5 (a shadow batch leaves the serving graph resident) and gates 6 and 7
// (the exact float index build). The suite: HNSWInstallGuardTests.swift.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWInstallGuardTests {
    /// Gate 5 (SPEC B-16a): the serving graph stays resident,
    /// the serving float index and live count are kept, and the next query
    /// answers from that graph at the unchanged serving generation, without a
    /// rebuild. The batch does not bump the serving model's membership epoch
    /// either: a rebuild whose table read precedes a shadow batch still installs.
    @Test("Gate 5: a float batch into a shadow generation touches no resident structure of the serving generation")
    func shadowBatchKeepsServingGraphResident() async throws {
        let (storage, store, vectors) = try await seed()
        // A serving query builds the float index beside the resident graph.
        _ = try await store.findNearestFloat(
            probe: vectors["item-0"]!, modelID: Self.modelID, limit: 5)
        let servingGen = try await store.servingGeneration(for: Self.modelID)
        let liveBefore = await store.liveFloatCounts[Self.modelID]
        #expect(await store.floatIndexResident(for: Self.modelID),
            "setup: the serving query must build the float index")
        #expect(liveBefore == UInt32(Self.count), "setup: the live count must cover the seeded rows")
        let buildsBefore = await store.hnswBuildCount[Self.modelID] ?? 0

        _ = try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        // A new item and a new vector at a serving item's position, both into the shadow.
        let x = freshVector()
        try await store.addPayloads([Self.shadowInput("shadow-new", x), Self.shadowInput("item-3", x)])

        #expect(await store.hnswIndexResident(for: Self.modelID),
            "the serving graph must stay resident across a shadow batch")
        #expect(await store.floatIndexResident(for: Self.modelID),
            "the serving float index must stay resident across a shadow batch")
        #expect(await store.liveFloatCounts[Self.modelID] == liveBefore,
            "a shadow batch must not move the serving live count")

        // The serving query answers from the kept graph at the same
        // generation, and serves no shadow row.
        let hits = try await store.findNearestFloat(probe: x, modelID: Self.modelID, limit: Self.count)
        #expect(!hits.contains { $0.itemID == "shadow-new" },
            "a shadow row must not be served before publish; got \(hits.map(\.itemID))")
        let own = try await store.findNearestFloat(
            probe: vectors["item-3"]!, modelID: Self.modelID, limit: 1)
        #expect(own.first?.itemID == "item-3",
            "the serving row keeps its serving vector; got \(own.map(\.itemID))")
        #expect(try await store.servingGeneration(for: Self.modelID) == servingGen,
            "a shadow batch must not move the serving generation")
        try await expectServedFromGraph(store, "gate 5")
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == buildsBefore,
            "gate 5: the queries must be answered by the kept graph, not a rebuilt one")

        // The membership epoch: a shadow batch between a rebuild's table read
        // and its install leaves the install standing.
        var rng = SplitMix64IG(state: 0x0345_2026_1022_B16A)
        let y = randomVector(rng: &rng)
        await store._armHNSWInstallInterleave(at: .rebuild) { s in
            try await s.addPayloads([Self.shadowInput("shadow-during-rebuild", y)])
        }
        try await store.rebuildHNSWIndex(for: Self.modelID)
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == buildsBefore + 1,
            "a shadow batch must not bump the serving model's membership epoch: the rebuild whose read preceded it must install")
        #expect(await store.hnswIndexResident(for: Self.modelID), "gate 5: the rebuilt graph must be resident")
        await storage.close()
    }

    @Test("Gate 6a: a delete between the exact build's table read and its install is not served below the HNSW threshold")
    func exactBuildDropsInterleavedDelete() async throws {
        try await expectExactBuildDropsInterleavedDelete(metric: .cosine, context: "gate 6a")
    }

    @Test("Gate 6b: a delete between the exact build's table read and its install is not served under L2")
    func exactBuildDropsInterleavedDeleteUnderL2() async throws {
        try await expectExactBuildDropsInterleavedDelete(metric: .l2, context: "gate 6b")
    }

    @Test("Gate 7: a write between the exact build's table read and its install is served below the HNSW threshold")
    func exactBuildKeepsInterleavedWrite() async throws {
        let (storage, store, ledger, vectors) = try await seedExact()
        let x = freshVector()
        await store._armHNSWInstallInterleave(at: .exactBuild) { s in
            try await s.addPayload(
                itemID: "written-during-exact-build", vectorIndex: 0, payload: VectorPayload(floats: x),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        }
        // The first query runs the build and its interleaved write.
        _ = try await store.findNearestFloat(probe: vectors["item-0"]!, modelID: Self.modelID, limit: 5)
        await expectExactBuildAbandoned(store, ledger, "gate 7")

        let hits = try await store.findNearestFloat(probe: x, modelID: Self.modelID, limit: 5)
        #expect(hits.first?.itemID == "written-during-exact-build",
            "the write committed before the install must be the top hit of its own vector; got \(hits.map(\.itemID))")
        #expect(await store.floatIndexResident(for: Self.modelID),
            "gate 7: the next query must build the exact index")
        await storage.close()
    }
}

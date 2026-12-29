// ShadowSwapTests+SingleWrite.swift: a single write after a swap reaches the resident graph.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    // MARK: - Single write after a swap reaches the resident graph

    /// A publish installs the rebuilt HNSW graph and builds no float index.
    /// A single `addPayload` made before the model's next float query must
    /// still reach that graph (SPEC § 5, graph membership follows every
    /// write): (a) a new row is found by its own vector, and (b) a replaced
    /// row is found by its new vector and not by its old bytes. The
    /// next query builds the float index, finds the graph resident, skips the
    /// load and serves the graph, so a write the graph missed is invisible.
    @Test("single write after swap reaches the resident graph: new row and replaced vector")
    func singleWriteAfterSwapReachesResidentGraph() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        // Threshold below the corpus so the publish builds a graph and the
        // query routes to it.
        let store = VectorStore(storage: storage, hnswThreshold: 4)
        let count = 8

        var rng = makeRNG(seed: 0xA1A2_B3B4_C5C6_0005)
        try await populateServing(store: store, modelID: Self.modelID,
                                  count: count, rng: &rng, prefix: "old")
        _ = try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        let swapped = try await populateServing(store: store, modelID: Self.modelID,
                                                count: count, rng: &rng, prefix: "new")
        try await store.publishShadowGeneration(modelIDs: [Self.modelID])

        // The scenario: the swap's graph is resident and no float index is built.
        #expect(await store.hnswIndexResident(for: Self.modelID),
            "precondition: publishShadowGeneration must leave a resident graph")
        #expect(await store.floatIndexResident(for: Self.modelID) == false,
            "precondition: publishShadowGeneration must build no float index")
        let buildsAfterSwap = await store.hnswBuildCount[Self.modelID] ?? 0

        // The corpus is all-positive; mixed signs keep both written vectors
        // apart from every corpus row and from each other.
        let added: [Float] = [0.5, -0.5, 0.5, -0.5, 0.5, -0.5, 0.5, -0.5]
        let replacement: [Float] = [-0.5, 0.5, 0.5, -0.5, -0.5, 0.5, 0.5, -0.5]
        let replaced = swapped[0]
        let now = Date(timeIntervalSince1970: 1_700_000_100)

        // (a) A new row.
        try await store.addPayload(
            itemID: "added", vectorIndex: 0, payload: VectorPayload(floats: added),
            modelID: Self.modelID, modelVersion: "1", filedAt: now)
        // (b) A replace of an existing row's vector.
        try await store.addPayload(
            itemID: replaced.id, vectorIndex: 0, payload: VectorPayload(floats: replacement),
            modelID: Self.modelID, modelVersion: "1", filedAt: now)

        // Self-probe (a): the new row is its own nearest neighbour at distance ~0.
        let addedHit = try await store.findNearestFloat(
            probe: added, modelID: Self.modelID, limit: 1).first
        #expect(addedHit?.itemID == "added",
            "(a) the new row must be served; top hit was \(String(describing: addedHit?.itemID))")
        #expect((addedHit?.distance ?? Int.max) <= 1,
            "(a) the new row's self-distance must be ~0; got \(String(describing: addedHit?.distance))")

        // Self-probe (b): the replaced row answers its new vector at distance ~0.
        let replacedHit = try await store.findNearestFloat(
            probe: replacement, modelID: Self.modelID, limit: 1).first
        #expect(replacedHit?.itemID == replaced.id,
            "(b) the replaced row must be served by its new vector; top hit was \(String(describing: replacedHit?.itemID))")
        #expect((replacedHit?.distance ?? Int.max) <= 1,
            "(b) the replaced row's self-distance must be ~0; got \(String(describing: replacedHit?.distance))")

        // (b) The old bytes are not served: the replaced row is not at distance ~0
        // from its former vector.
        let oldProbe = try await store.findNearestFloat(
            probe: replaced.v, modelID: Self.modelID, limit: count + 1)
        #expect(!oldProbe.contains { $0.itemID == replaced.id && $0.distance <= 1 },
            "(b) the replaced row's old bytes must not be served")

        // The swap's graph answered, at the serving generation, without a rebuild.
        #expect(await store.lastServedGraphGeneration(for: Self.modelID) == 1,
            "the resident graph must answer the queries at serving generation 1")
        #expect((await store.hnswBuildCount[Self.modelID] ?? 0) == buildsAfterSwap,
            "the queries must be answered by the swap's graph, not a rebuilt one")
    }
}

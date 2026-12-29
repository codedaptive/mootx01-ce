// BatchFloatResidentSwapTests.swift
//
// Batch float writes against the resident float lanes, over real SQLite with the store's write mirror,
// HNSW install guard, shadow swap and load reconciliation working together. Its tests started in the
// unit suite of the same display name, unchanged. Here: the resident graph after a shadow swap under
// disk-backed storage. Fixtures: BatchFloatResidentSwapTests+Fixtures.swift. Rust twin pairs by test
// name: rust/tests/shadow_swap_tests/ (resident_graph_after_swap.rs).

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

@Suite("Shadow swap lifecycle: build, publish, reclaim and crash recovery", .scratchDirectory)
struct BatchFloatResidentSwapTests {
    /// A batch replacement updates the graph installed by the swap under diskBacked.
    @Test("batch write after swap keeps the resident graph under diskBacked")
    func batchWriteAfterSwapKeepsResidentGraphUnderDiskBacked() async throws {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL("batch-drop-disk", "sqlite3"), busyTimeout: 5.0),
            residencyHint: .diskBacked))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        // Threshold below the corpus so the publish builds a graph.
        let store = VectorStore(storage: storage, hnswThreshold: 4)
        let count = 8

        var rng = makeRNG(seed: 0xA1A2_B3B4_C5C6_0006)
        try await populateServing(store: store, modelID: Self.modelID,
                                  count: count, rng: &rng, prefix: "old")
        _ = try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        let swapped = try await populateServing(store: store, modelID: Self.modelID,
                                                count: count, rng: &rng, prefix: "new")
        try await store.publishShadowGeneration(modelIDs: [Self.modelID])

        try #require(await store.hnswIndexResident(for: Self.modelID),
            "precondition: publishShadowGeneration must leave a resident graph under diskBacked")

        // The corpus is all-positive; mixed signs keep the replacement apart
        // from every corpus row.
        let replacement: [Float] = [-0.5, 0.5, 0.5, -0.5, -0.5, 0.5, 0.5, -0.5]
        let replaced = swapped[0]
        try await store.addPayloads([VectorPayloadInput(
            itemID: replaced.id, vectorIndex: 0, payload: VectorPayload(floats: replacement),
            modelID: Self.modelID, modelVersion: "1",
            filedAt: Date(timeIntervalSince1970: 1_700_000_100))])

        #expect(await store.hnswIndexResident(for: Self.modelID),
            "a float batch replacement must keep the resident graph under diskBacked")

        // The replaced row answers its new vector at distance ~0.
        let replacedHit = try await store.findNearestFloat(
            probe: replacement, modelID: Self.modelID, limit: 1).first
        #expect(replacedHit?.itemID == replaced.id,
            "the replaced row must be served by its new vector; top hit was \(String(describing: replacedHit?.itemID))")
        #expect((replacedHit?.distance ?? Int.max) <= 1,
            "the replaced row's self-distance must be ~0; got \(String(describing: replacedHit?.distance))")
        // The old bytes are not served.
        let oldProbe = try await store.findNearestFloat(
            probe: replaced.v, modelID: Self.modelID, limit: count + 1)
        #expect(!oldProbe.contains { $0.itemID == replaced.id && $0.distance <= 1 },
            "the replaced row's old bytes must not be served")
    }
}

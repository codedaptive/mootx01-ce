// BatchFloatResidentCoherenceTests.swift
//
// Batch float writes against the resident float lanes, over real SQLite with the store's write mirror,
// HNSW install guard, shadow swap and load reconciliation working together. Its tests started in the
// unit suite of the same display name, unchanged. Here: float lane coherence across models. Fixtures:
// BatchFloatResidentCoherenceTests+Fixtures.swift. Rust twin pairs by test name:
// rust/src/vector_store/float_coherence_tests.rs.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

@Suite("Float lane coherence", .serialized, .scratchDirectory)
struct BatchFloatResidentCoherenceTests {
    @Test("a float batch keeps the indexes of written and unwritten models")
    func batchKeepsTouchedAndUntouchedModelsFloatIndexes() async throws {
        let store = try await makeStore()
        try await add(store, "a", [1, 0], model: "m1")
        try await add(store, "b", [0, 1], model: "m2")
        _ = try await store.findNearestFloat(probe: [1, 0], modelID: "m1", limit: 1)
        _ = try await store.findNearestFloat(probe: [1, 0], modelID: "m2", limit: 1)
        #expect(await store.floatIndexResident(for: "m1"))
        #expect(await store.floatIndexResident(for: "m2"))

        try await store.addPayloads([VectorPayloadInput(itemID: "c", vectorIndex: 0,
            payload: VectorPayload(floats: [1, 1]), modelID: "m1", modelVersion: "1", filedAt: Self.now)])

        #expect(await store.floatIndexResident(for: "m1"), "the written model's index stays resident")
        #expect(await store.floatIndexResident(for: "m2"), "a model the batch did not write keeps its index")
        let hits = try await store.findNearestFloat(probe: [1, 1], modelID: "m1", limit: 2)
        #expect(hits.map(\.itemID) == ["c", "a"])
    }
}

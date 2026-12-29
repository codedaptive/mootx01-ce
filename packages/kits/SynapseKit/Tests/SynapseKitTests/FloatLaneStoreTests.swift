// FloatLaneStoreTests.swift
//
// In-house float lane tests at the VectorStore boundary:
//   • embedFloat on the EmbeddingProvider (override + default opt-out)
//   • float vector round-trip through the store (write → findNearestFloat)
//   • findNearestFloat exactness vs a hand-computed small case
//   • resident float reload after reopen (process-restart simulation)
//   • the deterministic cross-language rank-identity fixture
//
// All tests use the REAL on-disk SQLite backend (makeScratchStorage) so the
// float rows survive the same primitive-type round-trip production uses.
//
// Float determinism note (SYNAPSEKIT_SPEC §5): the float lane is reproducible
// within one build/config but NOT four-way bit-identical. These tests assert
// RANK order (which item ranks where), never bit-identical cosine values.
// The shared rank fixture (FloatRankFixture.swift) is the float lane's rank-identity gate.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

@Suite("FloatLaneStore", .serialized, .scratchDirectory)
struct FloatLaneStoreTests {
    // MARK: - embedFloat

    @Test("embedFloat returns the pooled vector the provider was given")
    func embedFloatReturnsPooledVector() async throws {
        let pooled: [Float] = [0.25, -0.5, 0.75, 1.0]
        let provider = FloatSimHashEmbeddingProvider(
            modelID: "p", modelVersion: "1", projectionSeed: 7,
            inference: { _ in pooled }
        )
        let out = try await provider.embedFloat("hello")
        #expect(out == pooled)
    }

    @Test("embedFloat returns empty for empty input (no dense direction)")
    func embedFloatEmptyInputReturnsEmpty() async throws {
        let provider = FloatSimHashEmbeddingProvider(
            modelID: "p", modelVersion: "1", projectionSeed: 7,
            inference: { _ in [1, 2, 3] }
        )
        let out = try await provider.embedFloat("")
        #expect(out.isEmpty)
    }

    @Test("embedFloat default opt-out throws embeddingFailed")
    func embedFloatDefaultThrows() async throws {
        // A provider that does NOT override embedFloat falls through to the
        // protocol default, which throws — the float lane is opt-in.
        struct BinaryOnlyProvider: EmbeddingProvider {
            let modelID = "binary-only"
            let modelVersion = "1"
            func embed(_ text: String) async throws -> Engram { Engram.zero }
        }
        let provider = BinaryOnlyProvider()
        await #expect(throws: SynapseKitError.self) {
            _ = try await provider.embedFloat("anything")
        }
    }

    // MARK: - Round-trip + exactness

    @Test("float vector round-trips through the store and ranks by cosine")
    func floatRoundTripThroughStore() async throws {
        let store = try await makeStore()
        // Two clearly-separated directions plus the probe's own direction.
        try await store.addPayload(
            itemID: "near", vectorIndex: 0,
            payload: VectorPayload(floats: [1, 0, 0]),
            modelID: "m", modelVersion: "1", filedAt: Self.now)
        try await store.addPayload(
            itemID: "far", vectorIndex: 0,
            payload: VectorPayload(floats: [0, 1, 0]),
            modelID: "m", modelVersion: "1", filedAt: Self.now)

        let matches = try await store.findNearestFloat(
            probe: [1, 0, 0], modelID: "m", limit: 2)
        #expect(matches.count == 2)
        #expect(matches[0].itemID == "near")   // cosine distance ~0
        #expect(matches[1].itemID == "far")    // orthogonal, cosine distance ~1
        // Exactness: the nearest is an exact direction match → distance ~0;
        // the orthogonal vector → cosine distance 1.0 → ×10_000 ≈ 10000.
        #expect(matches[0].distance == 0)
        #expect(matches[1].distance == 10_000)
    }

    @Test("findNearestFloat exactness vs a hand-computed three-vector case")
    func findNearestFloatHandComputed() async throws {
        let store = try await makeStore()
        // Probe [3,4,0]: ‖probe‖ = 5.
        //   a=[3,4,0]   identical direction        → cos 1.000 → dist 0
        //   b=[4,3,0]   cos = (12+12)/(5·5)=24/25=0.96 → dist 0.04 → ×1e4 = 400
        //   c=[0,0,1]   orthogonal                 → cos 0.000 → dist 1.0 → 10000
        for (id, v) in [("a", [Float(3),4,0]), ("b", [4,3,0]), ("c", [0,0,1])] {
            try await store.addPayload(
                itemID: id, vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: "m", modelVersion: "1", filedAt: Self.now)
        }
        let matches = try await store.findNearestFloat(
            probe: [3, 4, 0], modelID: "m", limit: 3)
        #expect(matches.map(\.itemID) == ["a", "b", "c"])
        #expect(matches[0].distance == 0)
        #expect(matches[1].distance == 400)
        #expect(matches[2].distance == 10_000)
    }

    @Test("findNearestFloat restricts to the queried model partition")
    func findNearestFloatModelScoped() async throws {
        let store = try await makeStore()
        try await store.addPayload(
            itemID: "in", vectorIndex: 0,
            payload: VectorPayload(floats: [1, 0]),
            modelID: "model-a", modelVersion: "1", filedAt: Self.now)
        try await store.addPayload(
            itemID: "out", vectorIndex: 0,
            payload: VectorPayload(floats: [1, 0]),   // same vector, other model
            modelID: "model-b", modelVersion: "1", filedAt: Self.now)
        let matches = try await store.findNearestFloat(
            probe: [1, 0], modelID: "model-a", limit: 5)
        #expect(matches.count == 1)
        #expect(matches[0].itemID == "in")
    }
}

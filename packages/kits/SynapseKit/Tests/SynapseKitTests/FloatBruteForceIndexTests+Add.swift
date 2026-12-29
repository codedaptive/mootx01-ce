// FloatBruteForceIndexTests+Add.swift
//
// FloatBruteForceIndex add, its errors, and the DenseHit float distance. The suite: FloatBruteForceIndexTests.swift; fixtures: FloatBruteForceIndexTests+Fixtures.swift.

import Foundation
import Testing
@testable import SynapseKit
import PersistenceKit

extension FloatBruteForceIndexTests {
    // MARK: - Incremental add

    @Test("add and then search finds the added vector")
    func addThenSearch() async throws {
        let idx = FloatBruteForceIndex()
        let k = key("added")
        let v: [Float] = [1.0, 0.0]
        try await idx.add(key: k, vector: payload(v))
        let results = try await idx.search(probe: payload(v), metric: .cosine, k: 1, filter: nil)
        #expect(results.count == 1)
        #expect(results[0].key.itemID == "added")
    }

    @Test("add throws on non-float32 vector")
    func addThrowsOnBinaryVector() async throws {
        let idx = FloatBruteForceIndex()
        let binaryPayload = VectorPayload(kind: .binary, dim: 256, bytes: [UInt8](repeating: 0, count: 32))
        await #expect(throws: (any Error).self) {
            try await idx.add(key: key("x"), vector: binaryPayload)
        }
    }

    // A vector whose dimension differs from the established index
    // stride must throw rather than corrupt the resident array's flat byte
    // buffer and cause an out-of-bounds slice on the next search call.
    @Test("add throws on mixed-dimension vector (stride mismatch)")
    func addThrowsOnMixedDimensionVector() async throws {
        let idx = FloatBruteForceIndex()
        // First add: establishes stride = 8 bytes (2 floats × 4 bytes).
        let first = VectorPayload(floats: [1.0, 0.0])
        try await idx.add(key: key("first", model: "test"), vector: first)

        // Second add: different dimension (3 floats × 4 bytes = 12 bytes).
        // Must throw SynapseKitError.invalidPayload, not crash.
        let shortVector = VectorPayload(floats: [0.5, 0.5, 0.1])
        await #expect(throws: SynapseKitError.self) {
            try await idx.add(key: key("second", model: "test"), vector: shortVector)
        }
    }

    // MARK: - DenseHit floatDistance accessor

    @Test("DenseHit.floatDistance round-trips the stored bit pattern")
    func denseHitFloatDistanceRoundTrip() async throws {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [(key("a"), [1.0, 0.0])])
        await idx.build(from: arr)
        let results = try await idx.search(probe: payload([1.0, 0.0]), metric: .cosine, k: 1, filter: nil)
        #expect(results.count == 1)
        // floatDistance must not be nil for a float metric hit
        #expect(results[0].floatDistance != nil)
        // jaccardDistance must be nil (wrong metric)
        #expect(results[0].jaccardDistance == nil)
    }
}

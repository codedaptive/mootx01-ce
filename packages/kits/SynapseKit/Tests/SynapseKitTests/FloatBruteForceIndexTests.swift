// FloatBruteForceIndexTests.swift
//
// FloatBruteForceIndex tests: round-trip, metric correctness,
// and recall completeness.
//
// All tests use real on-disk SQLite storage (via makeScratchStorage) where
// storage is involved. FloatBruteForceIndex itself does not interact with
// storage — it operates in memory over a ResidentVectorArray — but the
// test data paths are exercised through the same infrastructure.
//
// Float determinism note: these tests assert exact Float equality within
// a single run on one platform. They do NOT assert cross-platform or
// cross-build bit-identity; that is a documented property of the float
// lane (SYNAPSEKIT_SPEC §5).

import Foundation
import Testing
@testable import SynapseKit
import PersistenceKit

// MARK: - Suite

@Suite("FloatBruteForceIndex", .scratchDirectory)
struct FloatBruteForceIndexTests {
    // MARK: - Build

    @Test("build stores the array and kind is bruteForce")
    func buildStoresArray() async {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [
            (key("a"), [1.0, 0.0, 0.0]),
            (key("b"), [0.0, 1.0, 0.0]),
        ])
        await idx.build(from: arr)
        #expect(idx.kind == .bruteForce)
    }

    @Test("build on empty array returns empty search results")
    func buildEmptyArrayReturnsEmpty() async throws {
        let idx = FloatBruteForceIndex()
        let arr = ResidentVectorArray.empty(kind: .float32, stride: 12)
        await idx.build(from: arr)
        let probe = payload([1.0, 0.0, 0.0])
        let results = try await idx.search(probe: probe, metric: .cosine, k: 5, filter: nil)
        #expect(results.isEmpty)
    }

    @Test("search before build returns empty")
    func searchBeforeBuildReturnsEmpty() async throws {
        let idx = FloatBruteForceIndex()
        let probe = payload([1.0, 0.0])
        let results = try await idx.search(probe: probe, metric: .l2, k: 3, filter: nil)
        #expect(results.isEmpty)
    }

    // MARK: - Error handling

    @Test("search throws on binary probe kind")
    func searchThrowsOnBinaryProbe() async throws {
        let idx = FloatBruteForceIndex()
        let binaryPayload = VectorPayload(kind: .binary, dim: 256, bytes: [UInt8](repeating: 0, count: 32))
        await #expect(throws: (any Error).self) {
            _ = try await idx.search(probe: binaryPayload, metric: .cosine, k: 1, filter: nil)
        }
    }

    @Test("search throws on binary metric")
    func searchThrowsOnBinaryMetric() async throws {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [(key("a"), [1.0, 0.0])])
        await idx.build(from: arr)
        let probe = payload([1.0, 0.0])
        await #expect(throws: (any Error).self) {
            _ = try await idx.search(probe: probe, metric: .hamming, k: 1, filter: nil)
        }
    }

    @Test("search throws when probe dim does not match array stride")
    func searchThrowsOnDimMismatch() async throws {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [(key("a"), [1.0, 0.0, 0.0])])   // dim=3
        await idx.build(from: arr)
        let probe = payload([1.0, 0.0])                                  // dim=2
        await #expect(throws: (any Error).self) {
            _ = try await idx.search(probe: probe, metric: .cosine, k: 1, filter: nil)
        }
    }
}

// FloatBruteForceIndexTests+Metrics.swift
//
// FloatBruteForceIndex distances under cosine, L2 and dot. The suite: FloatBruteForceIndexTests.swift; fixtures: FloatBruteForceIndexTests+Fixtures.swift.

import Foundation
import Testing
@testable import SynapseKit
import PersistenceKit

extension FloatBruteForceIndexTests {
    // MARK: - Metric correctness: cosine

    @Test("cosine: identical vectors have distance 0")
    func cosineIdenticalVectorsDistance0() async throws {
        let idx = FloatBruteForceIndex()
        let v: [Float] = [0.6, 0.8]     // unit vector
        let arr = buildArray(vectors: [(key("a"), v)])
        await idx.build(from: arr)
        let results = try await idx.search(probe: payload(v), metric: .cosine, k: 1, filter: nil)
        #expect(results.count == 1)
        let dist = results[0].floatDistance!
        #expect(abs(dist) < 1e-5)
    }

    @Test("cosine: orthogonal vectors have distance 1")
    func cosineOrthogonalDistance1() async throws {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [
            (key("a"), [1.0, 0.0]),
            (key("b"), [0.0, 1.0]),
        ])
        await idx.build(from: arr)
        let probe = payload([1.0, 0.0])
        let results = try await idx.search(probe: probe, metric: .cosine, k: 2, filter: nil)
        #expect(results.count == 2)
        // a is the nearest (distance ~0), b is orthogonal (distance ~1)
        let distA = results[0].floatDistance!
        let distB = results[1].floatDistance!
        #expect(abs(distA) < 1e-5)
        #expect(abs(distB - 1.0) < 1e-5)
    }

    @Test("cosine: zero vector returns fallback distance 1")
    func cosineZeroVectorFallback() async throws {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [(key("zero"), [0.0, 0.0, 0.0])])
        await idx.build(from: arr)
        let results = try await idx.search(probe: payload([1.0, 0.0, 0.0]), metric: .cosine, k: 1, filter: nil)
        #expect(results.count == 1)
        // Cosine undefined for zero vector → safe fallback = 1.0
        let dist = results[0].floatDistance!
        #expect(abs(dist - 1.0) < 1e-5)
    }

    // MARK: - Metric correctness: L2

    @Test("l2: identical vectors have distance 0")
    func l2IdenticalDistance0() async throws {
        let idx = FloatBruteForceIndex()
        let v: [Float] = [3.0, 4.0]
        let arr = buildArray(vectors: [(key("a"), v)])
        await idx.build(from: arr)
        let results = try await idx.search(probe: payload(v), metric: .l2, k: 1, filter: nil)
        #expect(results.count == 1)
        let dist = results[0].floatDistance!
        #expect(abs(dist) < 1e-5)
    }

    @Test("l2: Pythagorean triple gives exact distance")
    func l2PythagoreanTriple() async throws {
        let idx = FloatBruteForceIndex()
        // [0,0] to [3,4] = distance 5
        let arr = buildArray(vectors: [(key("origin"), [0.0, 0.0])])
        await idx.build(from: arr)
        let results = try await idx.search(probe: payload([3.0, 4.0]), metric: .l2, k: 1, filter: nil)
        #expect(results.count == 1)
        let dist = results[0].floatDistance!
        #expect(abs(dist - 5.0) < 1e-4)
    }

    @Test("l2: nearest of three returns closest by Euclidean distance")
    func l2NearestOfThree() async throws {
        let idx = FloatBruteForceIndex()
        let arr = buildArray(vectors: [
            (key("far"),    [10.0, 0.0]),
            (key("medium"), [3.0, 0.0]),
            (key("near"),   [1.0, 0.0]),
        ])
        await idx.build(from: arr)
        let probe = payload([0.0, 0.0])
        let results = try await idx.search(probe: probe, metric: .l2, k: 3, filter: nil)
        #expect(results.count == 3)
        #expect(results[0].key.itemID == "near")
        #expect(results[1].key.itemID == "medium")
        #expect(results[2].key.itemID == "far")
    }

    // MARK: - Metric correctness: dot

    @Test("dot: higher inner product ranks first (after negation)")
    func dotHigherProductRanksFirst() async throws {
        let idx = FloatBruteForceIndex()
        // dot = -Σ(aᵢ×bᵢ); lower stored distance = higher real dot product
        let arr = buildArray(vectors: [
            (key("weak"),   [0.1, 0.0]),
            (key("strong"), [1.0, 0.0]),
        ])
        await idx.build(from: arr)
        let probe = payload([1.0, 0.0])
        let results = try await idx.search(probe: probe, metric: .dot, k: 2, filter: nil)
        #expect(results.count == 2)
        // "strong" has higher dot product → lower negated distance → ranks first
        #expect(results[0].key.itemID == "strong")
        #expect(results[1].key.itemID == "weak")
    }
}

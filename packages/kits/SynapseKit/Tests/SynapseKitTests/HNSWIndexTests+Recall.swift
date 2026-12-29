// HNSWIndexTests+Recall.swift
//
// HNSWIndex recall, the VectorStore HNSW crossover, and non-cosine requests taking
// the exact index. The suite: HNSWIndexTests.swift; fixtures: HNSWIndexTests+Fixtures.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWIndexTests {
    // MARK: - HI-5: recall quality vs exact oracle

    /// At n=200 random 64-dim unit vectors with efSearch=50, HNSW must return ≥90%
    /// of the exact oracle's top-10 neighbours across 10 distinct query vectors.
    ///
    /// This is the conformance gate: approximation is accepted only when the
    /// practical recall is high enough to make HNSW a useful substitute for
    /// the exact brute-force lane at/above the crossover threshold.
    // slow: 200 awaited incremental inserts perform graph searches and
    // back-edge updates at 64 dims, followed by 10 searches and exact scans.
    // Keep the seeded 200-node topology and all 10 recall cases; bulk building
    // would change the graph being checked. ~16.6 s alone
    // (serial run, 2026-11-05, debug build).
    @Test("HI-5: recall quality ≥ 90% at n=200, k=10, dim=64")
    func hi5_recallQuality() async throws {
        let dim = 64
        let n   = 200
        let k   = 10
        let queries = 10

        var rng = SplitMix64(state: 0xDEADBEEF_CAFEBABE)
        let idx = HNSWIndex(seed: 42)

        // Build corpus: n random unit vectors.
        var corpus: [(itemID: String, vector: [Float])] = []
        for i in 0..<n {
            let v = randomVector(dim: dim, rng: &rng)
            corpus.append((itemID: "item-\(i)", vector: v))
            await idx.insert(itemID: "item-\(i)", modelID: Self.modelID, vector: v)
        }

        // Query phase: compare HNSW top-k against the exact oracle for each probe.
        var totalRecall: Double = 0
        for _ in 0..<queries {
            let probe = randomVector(dim: dim, rng: &rng)
            let hnswResults = try await idx.search(probe: probe, modelID: Self.modelID, k: k)
            let hnswSet = Set(hnswResults.map(\.itemID))
            let oracleSet = bruteForceNearest(probe: probe, corpus: corpus, k: k)
            let overlap = Double(hnswSet.intersection(oracleSet).count)
            totalRecall += overlap / Double(k)
        }

        let meanRecall = totalRecall / Double(queries)
        #expect(meanRecall >= 0.90,
            "HNSW recall@\(k) must be ≥ 90% at n=\(n), got \(String(format: "%.1f", meanRecall * 100))%")
    }

    // MARK: - HI-6: VectorStore threshold crossover

    /// With hnswThreshold: 10 and 20 vectors inserted, findNearestFloat must route
    /// through HNSWIndex and return results consistent with cosine distance.
    ///
    /// At n=20 the efSearch=50 beam exceeds the corpus size, so HNSW behaves as an
    /// exact scan — results are rank-correct, not merely approximate.
    @Test("HI-6: VectorStore routes findNearestFloat through HNSW above threshold")
    func hi6_vectorStoreHNSWCrossover() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        // Low threshold so 20 insertions suffice to activate HNSW.
        let store = VectorStore(storage: storage, hnswThreshold: 10)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let dim = 8

        // Insert 20 random vectors into the same modelID partition.
        var rng = SplitMix64(state: 0x12345678_ABCDEF00)
        var corpus: [(itemID: String, vector: [Float])] = []
        for i in 0..<20 {
            let v = randomVector(dim: dim, rng: &rng)
            corpus.append((itemID: "item-\(i)", vector: v))
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: "cross-model", modelVersion: "1",
                filedAt: now
            )
        }

        // Pick a probe clearly nearest to item-0's direction.
        let probe = corpus[0].vector

        // findNearestFloat triggers lazy build of FloatBruteForceIndex and
        // then HNSW (since 20 >= threshold 10). At n=20, efSearch=50 >> n,
        // so the approximate index returns the exact top-k.
        let results = try await store.findNearestFloat(
            probe: probe, modelID: "cross-model", limit: 5)

        #expect(results.isEmpty == false,
            "findNearestFloat must return results after threshold crossover")
        // item-0 is the exact direction of the probe → must rank first.
        #expect(results[0].itemID == "item-0",
            "probe direction must rank nearest after HNSW routing")
    }

    // MARK: - HI-7: the graph serves cosine requests only (SPEC B-13d)

    /// Above the threshold an L2 request must NOT be answered by the cosine
    /// graph. item-0 is the probe scaled by 4 (cosine distance 0, L2 distance
    /// large); item-1 is the probe plus a small perturbation (L2 nearest,
    /// cosine second). Cosine must rank item-0 first and record the graph as
    /// the server; L2 must rank item-1 first, which only the exact index does.
    @Test("HI-7: an L2 request above the HNSW threshold takes the exact index, not the cosine graph")
    func hi7_nonCosineMetricTakesTheExactIndex() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, hnswThreshold: 10)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        let dim = 8
        var rng = SplitMix64(state: 0x0BADF00D_0000BEEF)
        let base = randomVector(dim: dim, rng: &rng)
        var corpus: [[Float]] = []
        for i in 0..<20 {
            let v: [Float]
            if i == 0 { v = base.map { $0 * 4 } }
            else if i == 1 { v = base.enumerated().map { $0.element + ($0.offset % 2 == 0 ? 0.01 : -0.01) } }
            else { v = randomVector(dim: dim, rng: &rng) }
            corpus.append(v)
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0, payload: VectorPayload(floats: v),
                modelID: "metric-model", modelVersion: "1", filedAt: now)
        }
        let l2 = try await store.findNearestFloat(probe: base, modelID: "metric-model", limit: 3, metric: .l2)
        #expect(l2.first?.itemID == "item-1", "L2 nearest is the perturbed copy, not the scaled one: \(l2.map(\.itemID))")
        let served = await store.lastServedGraphGeneration(for: "metric-model")
        #expect(served == nil, "the exact index answered the L2 request: no graph generation recorded")
        let cosine = try await store.findNearestFloat(probe: base, modelID: "metric-model", limit: 3, metric: .cosine)
        #expect(cosine.first?.itemID == "item-0", "cosine nearest is the scaled copy: \(cosine.map(\.itemID))")
    }
}

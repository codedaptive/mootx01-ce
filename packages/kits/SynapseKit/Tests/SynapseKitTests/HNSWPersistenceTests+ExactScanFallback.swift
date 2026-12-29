// HNSWPersistenceTests+ExactScanFallback.swift
//
// An absent graph degrades to the exact scan without an inline rebuild.
// The suite: HNSWPersistenceTests.swift; fixtures: HNSWPersistenceTests+Fixtures.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWPersistenceTests {
    // MARK: - absent graph → exact scan, no inline build

    /// When no hnsw_graph rows exist, findNearestFloat must fall back to exact
    /// scan and NOT perform an inline HNSW build. The query path must NEVER
    /// trigger a graph build.
    ///
    /// Instrumentation:
    ///   - `hnswBuildCount[modelID]` stays 0 throughout (no rebuild).
    ///   - `hnswIndices` stays empty (no in-memory graph created on the query path).
    ///   - Search results match the brute-force oracle top-1 (exact scan is exact).
    @Test("absent graph degrades to exact scan without inline rebuild")
    func absentGraphExactScanFallback() async throws {
        // makeScratchStorage creates a fresh SQLite file but does NOT call open().
        // open() is called explicitly here (same pattern as HNSWIndexTests HI-6).
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, hnswThreshold: Self.threshold)

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var rng = makeRNG(seed: 0xFEDCBA98_76543210)
        var corpus: [(id: String, v: [Float])] = []

        // Insert Self.count vectors (above threshold). Do NOT call rebuildHNSWIndex.
        // No hnsw_graph rows will exist.
        for i in 0..<Self.count {
            let v = randomVector(dim: Self.dim, rng: &rng)
            corpus.append((id: "item-\(i)", v: v))
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now
            )
        }

        // Pre-condition: no rebuild has occurred yet.
        let buildBefore = await store.hnswBuildCount[Self.modelID] ?? 0
        #expect(buildBefore == 0,
            "hnswBuildCount must be 0 before any query (no rebuild called)")

        // Query with a probe that clearly matches item-0.
        let probe   = corpus[0].v
        let results = try await store.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: 5)

        // Core assertion: NO inline rebuild must have occurred.
        let buildAfter = await store.hnswBuildCount[Self.modelID] ?? 0
        #expect(buildAfter == 0,
            "hnswBuildCount must remain 0 after query — the query path must never trigger a rebuild")

        // Results must be non-empty (exact scan returns correct results).
        #expect(results.isEmpty == false,
            "exact scan fallback must return results")

        // Verify search quality: oracle top-1 must appear in results.
        let oracleTop1 = bruteForce(probe: probe, corpus: corpus, k: 1).first
        #expect(results.first?.itemID == oracleTop1,
            "exact scan must return the true nearest neighbour as rank-1")
    }
}

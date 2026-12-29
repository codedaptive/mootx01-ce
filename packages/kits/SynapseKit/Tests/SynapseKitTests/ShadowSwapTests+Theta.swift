// ShadowSwapTests+Theta.swift: a rebuild after a swap keeps its generation.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    // MARK: - Rebuild-after-swap test

    /// Complete a full swap to generation 1, then call rebuildHNSWIndex again
    /// (a standalone rebuild after the swap). Evict the resident
    /// float/HNSW indices, then query — the reloaded graph must serve correctly
    /// with lastServedGraphGeneration == 1 and no inline rebuild (hnswBuildCount
    /// unchanged by the query).
    ///
    /// rebuildHNSWIndex stamps the graph with the current serving generation before
    /// persisting, so the reloaded graph passes the generation check.
    @Test("THETA-after-swap: rebuild after swap persists correct generation, reloads correctly")
    func thetaAfterSwap_rebuildPreservesGeneration() async throws {
        let url = scratchURL("theta", "sqlite3")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0),
            residencyHint: .ramResident
        ))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        // Threshold below corpus count so HNSW path is exercised.
        let store = VectorStore(storage: storage, hnswThreshold: 4)

        var rng = makeRNG(seed: 0xC1C2_D3D4_E5E6_0004)
        let now = Date(timeIntervalSince1970: 1_720_000_000)
        let count = 8

        // Populate serving gen 0 and build initial HNSW graph.
        for i in 0..<count {
            let v = randomVector(dim: Self.dim, rng: &rng)
            try await store.addPayload(
                itemID: "old-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now
            )
        }
        try await store.rebuildHNSWIndex(for: Self.modelID)

        // Full swap to generation 1.
        _ = try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        for i in 0..<count {
            let v = randomVector(dim: Self.dim, rng: &rng)
            try await store.addPayload(
                itemID: "new-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now.addingTimeInterval(Double(i))
            )
        }
        try await store.publishShadowGeneration(modelIDs: [Self.modelID])
        try await store.reclaimSupersededGenerations(batchLimit: nil)

        // Verify serving generation is 1 by checking next shadow gen is 2.
        let nextGens = try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        let nextShadow = try #require(nextGens[Self.modelID])
        #expect(nextShadow == 2,
            "THETA-after-swap: next shadow after gen-1 serving must be 2; got \(nextShadow)")
        // Do NOT publish this shadow — it's only used to verify serving gen.

        // Rebuild HNSW directly after the swap (a standalone rebuild, as a retrain's
        // post-publish loop in CorpusKit makes).
        // This stamps the graph with the current serving gen (1) before
        // persisting — so the rows in hnsw_graph have generation=1, not 0.
        try await store.rebuildHNSWIndex(for: Self.modelID)
        let buildCounts = await store.hnswBuildCount
        let buildCountAfterTheta = buildCounts[Self.modelID] ?? 0

        // Evict all resident indices — the next query must load from hnsw_graph.
        await store.evictFloatIndices()
        let notResidentAfterEvict = await store.hnswIndexResident(for: Self.modelID)
        #expect(!notResidentAfterEvict,
            "THETA-after-swap: HNSW must not be resident after evict")

        // Query — must load the persisted graph (gen-1 rows) and serve results.
        // The graph loads from hnsw_graph when its generation matches the serving
        // generation; otherwise the exact scan runs. Either path must return non-empty generation-1 results.
        let probe = randomVector(dim: Self.dim, rng: &rng)
        let results = try await store.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: count)
        #expect(!results.isEmpty,
            "THETA-after-swap: findNearestFloat must return results after THETA rebuild + evict")
        for m in results {
            #expect(m.itemID.hasPrefix("new-"),
                "THETA-after-swap: results must come from gen-1 corpus (new-*), got '\(m.itemID)'")
            #expect(m.generation == 1,
                "THETA-after-swap: VectorMatch.generation must be 1, got \(m.generation)")
        }

        // The query must have loaded the persisted graph (not triggered an
        // additional inline rebuild). Build count must not have increased.
        let buildCountsAfter = await store.hnswBuildCount
        let buildCountAfterQuery = buildCountsAfter[Self.modelID] ?? 0
        #expect(buildCountAfterQuery == buildCountAfterTheta,
            "THETA-after-swap: query must not trigger an inline rebuild (before=\(buildCountAfterTheta), after=\(buildCountAfterQuery))")

        // lastServedGraphGeneration must report generation 1 (not nil, not 0).
        let servedGen = await store.lastServedGraphGeneration(for: Self.modelID)
        #expect(servedGen == 1,
            "THETA-after-swap: lastServedGraphGeneration must be 1 after HNSW-served query; got \(String(describing: servedGen))")
    }
}

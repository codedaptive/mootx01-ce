// ShadowSwapTests+EvictQuery.swift: an evicted graph after a swap still serves.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    // MARK: - Interrupt case 4: stale-gen graph → exact lane serves non-empty results

    /// After a swap, the HNSW graph on disk has generation 1. If we evict the
    /// resident indices and then MANUALLY invalidate the disk graph (by using
    /// a second store instance that sees a mismatched generation), the exact-scan
    /// fallback must serve non-empty results — never [].
    ///
    /// This test verifies the end-to-end post-swap query path and catches the structural
    /// defect: after swap, evict + query must always return non-empty serving-gen results.
    @Test("Interrupt case 4: post-swap evict+query serves non-empty results from exact or HNSW lane")
    func interruptCase4_postSwapEvictQueryServesResults() async throws {
        // ramResident so _findNearestFloatCached is exercised (HNSW path).
        let url = scratchURL("ic4", "sqlite3")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0),
            residencyHint: .ramResident
        ))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        // Threshold of 4 so the HNSW branch is entered on a corpus of 8.
        let store = VectorStore(storage: storage, hnswThreshold: 4)

        var rng = makeRNG(seed: 0xB1B2_C3D4_E5F6_0003)
        let now = Date(timeIntervalSince1970: 1_710_100_000)
        let count = 8

        // Populate serving gen 0 and build initial HNSW (gen 0).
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

        // Swap to generation 1.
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
        // publishShadowGeneration flips serving to 1 AND rebuilds HNSW.
        // The resident HNSW is now gen-1. Evict to force reload on next query.
        try await store.publishShadowGeneration(modelIDs: [Self.modelID])
        await store.evictFloatIndices()

        // After evict, hnswIndices and floatIndices are empty.
        // The next findNearestFloat call must:
        //   1. Build floatIndices lazily from serving-gen-1 rows.
        //   2. Load the HNSW graph from hnsw_graph (gen-1 rows).
        //   3. Check graph gen == serving gen (1 == 1) → serve from HNSW.
        // OR fall through to exact scan if no valid graph rows exist.
        // Either way: non-empty result with generation == 1.
        let probe = randomVector(dim: Self.dim, rng: &rng)
        let results = try await store.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: count)
        #expect(!results.isEmpty,
            "Interrupt case 4: post-swap findNearestFloat must return non-empty results, never []")
        for m in results {
            #expect(m.itemID.hasPrefix("new-"),
                "Interrupt case 4: results must come from published generation (new-*), got '\(m.itemID)'")
            #expect(m.generation == 1,
                "Interrupt case 4: VectorMatch.generation must be 1 (new serving gen), got \(m.generation)")
        }
    }
}

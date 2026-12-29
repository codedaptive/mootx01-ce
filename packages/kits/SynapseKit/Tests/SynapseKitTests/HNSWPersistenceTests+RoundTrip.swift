// HNSWPersistenceTests+RoundTrip.swift
//
// The HNSW graph persists to hnsw_graph and loads on reopen without a rebuild.
// The suite: HNSWPersistenceTests.swift; fixtures: HNSWPersistenceTests+Fixtures.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWPersistenceTests {
    // MARK: - Persistence round-trip

    /// Build graph, assert rows written, close store, reopen, assert it
    /// loads from rows without rebuild.
    ///
    /// Persistence: `hnswGraphRowCount(for:)` must return > 0
    /// after rebuildHNSWIndex — direct row assertion against the hnsw_graph table.
    ///
    /// Restart: `hnswBuildCount[modelID]` is 1 on the first
    /// instance (rebuildHNSWIndex increments it) and MUST be 0 on the second
    /// instance (graph loaded from hnsw_graph rows, no rebuild). If this count
    /// were > 0 after reopen, the graph was rebuilt from float records.
    @Test("graph persists to hnsw_graph and loads on reopen without rebuild")
    func persistenceRoundTrip() async throws {
        // Use a fixed URL (not random) so we can reopen it.
        let url = scratchURL("hp1", "sqlite3")

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var rng = makeRNG()
        var corpus: [(id: String, v: [Float])] = []

        // ── Instance A: build and persist ────────────────────────────────
        let storageA = try await openStorage(at: url)
        let storeA   = VectorStore(storage: storageA, hnswThreshold: Self.threshold)

        for i in 0..<Self.count {
            let v = randomVector(dim: Self.dim, rng: &rng)
            corpus.append((id: "item-\(i)", v: v))
            try await storeA.addPayload(
                itemID: "item-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now
            )
        }

        // Rebuild: builds graph in memory, persists to hnsw_graph table.
        try await storeA.rebuildHNSWIndex(for: Self.modelID)

        // Verify instance A actually built (hnswBuildCount == 1).
        let buildCountA = await storeA.hnswBuildCount[Self.modelID] ?? 0
        #expect(buildCountA == 1,
            "rebuildHNSWIndex must increment hnswBuildCount to 1 on instance A")

        // Direct row count: hnsw_graph must have rows once the rebuild has persisted.
        let rowCountA = try await storeA.hnswGraphRowCount(for: Self.modelID)
        #expect(rowCountA > 0,
            "hnsw_graph must contain rows after rebuildHNSWIndex; got 0")

        // Close the SQLite connection. No new reads/writes after this.
        await storageA.close()

        // ── Instance B: reopen, load from rows, serve ────────────────────
        let storageB = try await openStorage(at: url)
        let storeB   = VectorStore(storage: storageB, hnswThreshold: Self.threshold)

        // The reopened store starts with hnswBuildCount 0: nothing has been rebuilt yet.
        let buildCountBefore = await storeB.hnswBuildCount[Self.modelID] ?? 0
        #expect(buildCountBefore == 0,
            "fresh VectorStore must have hnswBuildCount == 0 before any query")

        // Query: probe is item-0's vector (nearest to itself).
        let probe   = corpus[0].v
        let results = try await storeB.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: 5)

        // hnswBuildCount must still be 0 after the query: the graph was loaded from rows, not rebuilt.
        let buildCountAfter = await storeB.hnswBuildCount[Self.modelID] ?? 0
        #expect(buildCountAfter == 0,
            "hnswBuildCount must remain 0 after query — graph was loaded from rows, not rebuilt")

        // The query must return results (graph was loaded and is functional).
        #expect(results.isEmpty == false,
            "findNearestFloat must return results after graph load from rows")

        // item-0 is the probe direction — must rank first.
        #expect(results.first?.itemID == "item-0",
            "probe direction must rank nearest when served from loaded graph")

        await storageB.close()
    }
}

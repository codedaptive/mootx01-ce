// HNSWPersistenceTests+DeleteResurrection.swift
//
// A deleted vector does not come back as a live neighbour after reopen.
// The suite: HNSWPersistenceTests.swift; fixtures: HNSWPersistenceTests+Fixtures.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWPersistenceTests {
    // MARK: - No delete resurrection

    /// Tombstone a vector while the graph is on disk, reopen, assert the deleted
    /// item does NOT appear as a live neighbour.
    ///
    /// The graph on disk reflects the corpus at the time of the last rebuild.
    /// If a vector is deleted AFTER the rebuild (from the vectors table) but
    /// BEFORE the next rebuild, the graph topology still references the old node.
    /// When the graph is loaded on reopen, `loadFromGraphRows` silently skips nodes
    /// whose float vector is absent from the `vectors` table (per the docstring:
    /// "Nodes missing from this map are silently skipped"). This test verifies that
    /// the deleted item's nodeIdx is dropped from the loaded graph so it cannot
    /// surface as a search result.
    ///
    /// Implementation note: after deletion the graph is stale (references a node
    /// that has no float bytes). The next rebuild (a retrain's post-publish
    /// rebuild, a shadow swap) corrects this. Between deletion and that rebuild, the loaded graph
    /// silently omits the deleted node (correct: graceful degradation vs. full exact
    /// scan). This test asserts that stale tombstoned-and-deleted nodes do NOT
    /// resurface as neighbours.
    @Test("deleted vector does not resurface as live neighbour after reopen")
    func deleteResurrectionProof() async throws {
        let url = scratchURL("hp3", "sqlite3")

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var rng = makeRNG(seed: 0x1234_5678_9ABC_DEF0)
        var corpus: [(id: String, v: [Float])] = []

        // ── Instance A: insert corpus + build graph ───────────────────────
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
        try await storeA.rebuildHNSWIndex(for: Self.modelID)

        // Delete "item-1" from the vectors table (while the graph is persisted).
        // The hnsw_graph rows still reference item-1's nodeIdx — they are NOT
        // updated by deleteVector (stale topology; corrected by the next rebuild).
        try await storeA.deleteVector(
            itemID: "item-1", modelID: Self.modelID)

        await storageA.close()

        // ── Instance B: reopen — graph loads, item-1 node must be absent ─
        let storageB = try await openStorage(at: url)
        let storeB   = VectorStore(storage: storageB, hnswThreshold: Self.threshold)

        // Query with item-0's vector as probe. If item-1 has been silently
        // dropped from the loaded graph (as expected), it cannot appear in
        // results. We collect the full top-k and assert item-1 is absent.
        let probe   = corpus[0].v
        let results = try await storeB.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: Self.count)

        // Delete-resurrection proof: item-1 must not appear in the loaded graph's results.
        let resurrected = results.contains { $0.itemID == "item-1" }
        #expect(!resurrected,
            "deleted item must not appear as a live neighbour after reopen")

        // The query must still return results (other items are live).
        #expect(!results.isEmpty,
            "findNearestFloat must return results even after one item is deleted")

        // Pin the PATH, positively: a graph must be RESIDENT after the
        // query — buildCount == 0 alone is satisfied by the fallback scan
        // too (the absent-graph test's premise), so it cannot distinguish the loaded-graph
        // path from the fallback quietly excluding the tombstoned item.
        let loaded = await storeB.hnswIndexResident(for: Self.modelID)
        #expect(loaded,
            "path pin: an HNSW graph must be resident after the query — otherwise the exclusion came from the fallback scan")
        // And no rebuild produced it: resident + buildCount 0 = loaded.
        let buildCountB = await storeB.hnswBuildCount[Self.modelID] ?? 0
        #expect(buildCountB == 0,
            "path pin: the resident graph must come from loaded rows (buildCount 0), never a rebuild")

        await storageB.close()
    }
}

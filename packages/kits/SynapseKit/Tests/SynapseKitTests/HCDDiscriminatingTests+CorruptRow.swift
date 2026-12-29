// HCDDiscriminatingTests+CorruptRow.swift
//
// One corrupt hnsw_graph row at the store layer falls back to the exact scan.
// The suite: HCDDiscriminatingTests.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HCDDiscriminatingTests {
    // ── store-layer — one corrupt hnsw_graph row rejects the whole graph

    /// Verifies store-layer row validation (VectorStore._loadHNSWGraphIfPresent).
    ///
    /// One invalid row abandons the whole load: hnswIndexResident stays false and
    /// findNearestFloat falls back to exact scan.
    ///
    /// This test targets the STORE layer, not the engine layer (the persisted
    /// row validation suite). The
    /// bad row is written directly to the hnsw_graph SQLite table so that the
    /// store-layer decode path is exercised on reload.
    @Test("one corrupt hnsw_graph row at store layer rejects whole graph → exact scan fallback")
    func storeLayerCorruptRowFallsBackToExactScan() async throws {
        let url = scratchURL("hcd4", "sqlite3")

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var rng  = makeRNG(seed: 0xD4_F3_AB_CD_12_34_56_78)
        let storage = try await openStorage(at: url)
        let store   = VectorStore(storage: storage, hnswThreshold: Self.threshold)

        // Insert enough vectors to cross the HNSW threshold.
        for i in 0..<Self.count {
            let v = randomVector(dim: Self.dim, rng: &rng)
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.hnswModel, modelVersion: "1",
                filedAt: now
            )
        }

        // Rebuild: persists all nodes to the hnsw_graph table.
        try await store.rebuildHNSWIndex(for: Self.hnswModel)

        // Poison: insert one bad hnsw_graph row directly into storage.
        // node_idx=99999 avoids primary-key conflict with the valid rows [0..19].
        // layer = testHnswMaxPersistedLayer + 1 (= 33) fails the layer bounds check
        // in the store-layer decode loop, which abandons the whole graph load.
        _ = try await storage.rowStore.insert(
            table: "hnsw_graph",
            values: [
                "model_id":   .text(Self.hnswModel),
                "node_idx":   .int(Int64(99_999)),
                "node_id":    .text("_poison_node_"),
                "layer":      .int(Int64(testHnswMaxPersistedLayer + 1)),
                "neighbours": .blob(Data()),
                "generation": .int(0),
            ]
        )

        // deleteVector evicts the resident HNSW lane for hnswModel without
        // deleting hnsw_graph rows. The next findNearestFloat must reload from
        // hnsw_graph — where it will encounter the poison row.
        try await store.deleteVector(itemID: "item-0", modelID: Self.hnswModel)

        // Probe near item-0's direction to maximise the HNSW-vs-exact-scan
        // observable difference.
        let probe = randomVector(dim: Self.dim, rng: &rng)
        let results = try await store.findNearestFloat(
            probe: probe, modelID: Self.hnswModel, limit: Self.count)

        // The poison row rejects the whole graph → hnswIndices stays nil →
        //   hnswIndexResident = false → exact scan used.
        let resident = await store.hnswIndexResident(for: Self.hnswModel)
        #expect(!resident,
            "the poison hnsw_graph row (layer=\(testHnswMaxPersistedLayer + 1)) must cause the WHOLE graph load to be abandoned at the store layer. Pre-fix: `continue` silently skips the bad row and loads a partial graph (resident=true). Post-fix: `return` rejects the whole load (resident=false).")

        // Exact scan must still return non-empty results (count − 1 items remain).
        #expect(!results.isEmpty,
            "exact scan fallback must return results from the remaining \(Self.count - 1) items")
        #expect(!results.map(\.itemID).contains("item-0"),
            "the deleted item-0 must not appear in exact scan results")

        await storage.close()
    }
}

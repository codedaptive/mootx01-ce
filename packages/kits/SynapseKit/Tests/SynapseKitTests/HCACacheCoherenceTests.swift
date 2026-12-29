// HCACacheCoherenceTests.swift
//
// HNSW cache eviction on delete and destroy. Shared fixtures: SynapseKitTestSupport+IndexHNSWCoherence.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Suite: cache coherence

/// The HNSW lane must be invalidated alongside the float lane on delete and teardown.
@Suite("HNSW cache coherence after delete and teardown", .scratchDirectory)
struct HCACacheCoherenceTests {
    private static let modelID    = "hca-model"

    private static let dim        = 8

    private static let count      = 20   // above threshold (10)

    private static let threshold: UInt32 = 10

    private func openStorage(at url: URL) async throws -> any Storage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return storage
    }

    private func makeRNG(seed: UInt64 = 0xABCDEF01_23456789) -> SplitMix64HC {
        SplitMix64HC(state: seed)
    }

    private func randomVector(dim: Int, rng: inout SplitMix64HC) -> [Float] {
        var v = (0..<dim).map { _ in rng.nextFloat() }
        let norm = v.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
        guard norm > 0 else { return v }
        for i in v.indices { v[i] /= norm }
        return v
    }

    /// After rebuilding HNSW and then deleting a vector, findNearestFloat
    /// must NOT return the deleted item.
    ///
    /// _invalidateHNSWLane evicts hnswIndices[modelID] alongside floatIndices[modelID].
    /// The next findNearestFloat reloads from hnsw_graph; _loadHNSWGraphIfPresent
    /// re-derives node bytes from the vectors table, so the deleted item is excluded
    /// from the loaded graph.
    @Test("deleted vector not returned after HNSW rebuild")
    func deletedVectorNotReturnedAfterRebuild() async throws {
        let url = scratchURL("hca1", "sqlite3")

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var rng = makeRNG()
        let storage = try await openStorage(at: url)
        let store   = VectorStore(storage: storage, hnswThreshold: Self.threshold)

        // Insert enough vectors to cross the threshold.
        for i in 0..<Self.count {
            var v = randomVector(dim: Self.dim, rng: &rng)
            // item-1 gets a distinctive vector so it could plausibly rank near
            // a natural probe if the stale HNSW graph serves it.
            if i == 1 { v = [Float](repeating: 1.0 / Float(Self.dim).squareRoot(), count: Self.dim) }
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now
            )
        }

        // Rebuild: builds the HNSW graph in memory and persists it to
        // the hnsw_graph table. After this call hnswIndices[modelID] is resident.
        try await store.rebuildHNSWIndex(for: Self.modelID)

        // Delete item-1. This call must evict hnswIndices[modelID]
        // alongside floatIndices[modelID] so the stale graph cannot serve item-1.
        try await store.deleteVector(itemID: "item-1", modelID: Self.modelID)

        // Probe near item-1's direction to maximise the chance it would appear
        // if the stale graph is still resident.
        let probe = [Float](repeating: 1.0 / Float(Self.dim).squareRoot(), count: Self.dim)
        let results = try await store.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: Self.count)

        // item-1 must NOT appear.
        let resurrected = results.contains { $0.itemID == "item-1" }
        #expect(!resurrected,
            "deleted item-1 must not appear in findNearestFloat results; the HNSW graph must be evicted on deleteVector")

        await storage.close()
    }

    /// After destroyAllVectors, the hnsw_graph table must have zero rows.
    ///
    /// destroyAllVectors calls hnswIndices.removeAll() and deletes every hnsw_graph
    /// row, so storage stays consistent with the empty vectors table.
    ///
    /// Assertion: hnswGraphRowCount == 0 after destroyAllVectors. The findNearestFloat
    /// emptiness check cannot tell "rows deleted" from "exact scan returned empty",
    /// so the row count is asserted directly.
    @Test("destroyAllVectors deletes all hnsw_graph rows")
    func destroyAllVectorsDeletesGraphRows() async throws {
        let url = scratchURL("hca2", "sqlite3")

        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var rng = makeRNG(seed: 0xDEAD_BEEF_1234_5678)
        let storage = try await openStorage(at: url)
        let store   = VectorStore(storage: storage, hnswThreshold: Self.threshold)

        for i in 0..<Self.count {
            let v = randomVector(dim: Self.dim, rng: &rng)
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1",
                filedAt: now
            )
        }

        // Build the HNSW graph so it is resident in memory and on disk.
        try await store.rebuildHNSWIndex(for: Self.modelID)

        // Baseline: confirm rows were persisted.
        let rowsBefore = try await store.hnswGraphRowCount(for: Self.modelID)
        #expect(rowsBefore > 0, "setup: hnsw_graph must have rows after rebuildHNSWIndex")

        // Destroy ALL vectors (teardown path).
        try await store.destroyAllVectors()

        // hnsw_graph rows must be physically deleted from storage.
        let rowsAfter = try await store.hnswGraphRowCount(for: Self.modelID)
        #expect(rowsAfter == 0,
            "destroyAllVectors must delete all hnsw_graph rows; pre-fix code leaves the persisted graph topology intact on disk even after the vectors table is empty.")

        await storage.close()
    }
}

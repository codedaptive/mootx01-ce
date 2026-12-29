// HNSWPersistenceTests.swift
//
// Tests for HNSW graph persistence.
//
// Tests cover persistence, restart, membership reconciliation and exact fallback:
//
//   Persistence round-trip (persistence and restart):
//     Build a graph via rebuildHNSWIndex, assert hnsw_graph row count > 0
//     (persistence). Close the VectorStore and SQLite connection, reopen a
//     fresh VectorStore on the same file, assert hnswBuildCount == 0 AND results
//     match — graph loaded from rows, NOT rebuilt (restart).
//
//   Absent graph → exact scan, no inline build:
//     With no hnsw_graph rows and a corpus above the threshold, findNearestFloat
//     must return exact-scan results without triggering a rebuild (hnswBuildCount
//     stays 0 throughout).
//
//   No delete resurrection:
//     Tombstone a vector while the graph is on disk, reopen a fresh store,
//     assert the deleted item does NOT appear as a live neighbour.
//
// All tests use a low hnswThreshold (10) so a 20-vector corpus triggers the HNSW
// routing path without a 5 000-vector corpus.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Suite

@Suite("HNSW graph persistence across reopen", .scratchDirectory)
struct HNSWPersistenceTests {
    static let modelID = "hnsw-persist-model"

    static let dim     = 8

    static let count   = 20    // > threshold (10)

    static let threshold: UInt32 = 10

    @Test func loadReconcilesAddPayloadsRowsAfterReopen() async throws {
        let url = scratchURL("hp-membership-batch-reopen", "sqlite3")
        let (storageA, storeA) = try await seedPersistedTopology(at: url)
        let inputs = membershipInputs()
        try await storeA.addPayloads(inputs)
        await storageA.close()

        let storageB = try await openStorage(at: url)
        let storeB = VectorStore(storage: storageB, hnswThreshold: Self.threshold)
        try await expectReconciledHits(inputs, store: storeB)
        await storageB.close()
    }

    @Test func loadReconcilesSingleRowsWrittenBeforeFirstQuery() async throws {
        let url = scratchURL("hp-membership-single-reopen", "sqlite3")
        let (storageA, _) = try await seedPersistedTopology(at: url)
        await storageA.close()

        let storageB = try await openStorage(at: url)
        let storeB = VectorStore(storage: storageB, hnswThreshold: Self.threshold)
        let inputs = membershipInputs()
        for input in inputs {
            try await storeB.addPayload(
                itemID: input.itemID, vectorIndex: input.vectorIndex, payload: input.payload,
                modelID: input.modelID, modelVersion: input.modelVersion, filedAt: input.filedAt)
        }
        try await expectReconciledHits(inputs, store: storeB)
        await storageB.close()
    }

    @Test func reconciledLoadPersistsGrownTopologyOnFlush() async throws {
        let url = scratchURL("hp-membership-flush", "sqlite3")
        let (storageA, storeA) = try await seedPersistedTopology(at: url)
        let beforeCount = try await storeA.hnswGraphRowCount(for: Self.modelID)
        let inputs = membershipInputs()
        try await storeA.addPayloads(inputs)
        await storageA.close()

        let storageB = try await openStorage(at: url)
        let storeB = VectorStore(storage: storageB, hnswThreshold: Self.threshold)
        _ = try await storeB.findNearestFloat(
            probe: inputs[0].payload.asFloats(), modelID: Self.modelID, limit: 1)
        let servingGen = try await storeB.servingGeneration(for: Self.modelID)
        let servedGraphGen = await storeB.lastServedGraphGeneration(for: Self.modelID)
        #expect(servedGraphGen == servingGen, "flush test must exercise a reconciled HNSW load")
        try await storeB.flush()
        await storageB.close()

        let storageC = try await openStorage(at: url)
        let storeC = VectorStore(storage: storageC, hnswThreshold: Self.threshold)
        let afterCount = try await storeC.hnswGraphRowCount(for: Self.modelID)
        #expect(afterCount >= beforeCount + inputs.count,
            "flush must persist at least one new hnsw_graph row per reconciled node")
        let persistedIDs = persistedNodeIDs(try await persistedGraphRows(storageC))
        #expect(Set(inputs.map(\.itemID)).isSubset(of: persistedIDs),
            "a further reopen must find every reconciled node in hnsw_graph")
        try await expectReconciledHits(inputs, store: storeC)
        await storageC.close()
    }
}

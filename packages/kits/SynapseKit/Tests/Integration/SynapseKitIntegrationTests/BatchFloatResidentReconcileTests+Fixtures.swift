// BatchFloatResidentReconcileTests+Fixtures.swift
//
// The fixtures of BatchFloatResidentReconcileTests (BatchFloatResidentReconcileTests.swift).

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
@testable import SynapseKit

extension BatchFloatResidentReconcileTests {
    static let modelID = "hnsw-persist-model"
    static let count = 20    // > threshold (10)

    /// Seed `count` float rows under threshold 10 at `url`, rebuild and flush
    /// so a topology is persisted before new rows are written.
    func seedPersistedTopology(at url: URL) async throws -> (any Storage, VectorStore) {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0),
            residencyHint: .ramResident))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, hnswThreshold: 10)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var rng = SplitMix64(state: 0xABCDEF01_23456789)
        for i in 0..<Self.count {
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: signedUnitVector(dim: 8, rng: &rng)),
                modelID: Self.modelID, modelVersion: "1", filedAt: now)
        }
        try await store.rebuildHNSWIndex(for: Self.modelID)
        try await store.flush()
        #expect(try await store.hnswGraphRowCount(for: Self.modelID) > 0,
            "setup must persist a topology before new rows are written")
        return (storage, store)
    }

    func membershipInputs() -> [VectorPayloadInput] {
        var rng = SplitMix64(state: 0x1610_2026_1020_ABCD)
        let now = Date(timeIntervalSince1970: 1_700_000_001)
        return (0..<4).map { i in
            VectorPayloadInput(
                itemID: "added-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: signedUnitVector(dim: 8, rng: &rng)),
                modelID: Self.modelID, modelVersion: "1", filedAt: now)
        }
    }

    func expectReconciledHits(_ inputs: [VectorPayloadInput], store: VectorStore) async throws {
        let servingGen = try await store.servingGeneration(for: Self.modelID)
        let buildsBefore = await store.hnswBuildCount[Self.modelID] ?? 0
        for input in inputs {
            let hits = try await store.findNearestFloat(
                probe: input.payload.asFloats(), modelID: Self.modelID, limit: 1)
            #expect(hits.first?.itemID == input.itemID,
                "reconciled load must return \(input.itemID) as the top hit for its own vector")
            let servedGraphGen = await store.lastServedGraphGeneration(for: Self.modelID)
            #expect(servedGraphGen == servingGen,
                "reconciled query must serve HNSW at the serving generation, not exact fallback")
        }
        let buildsAfter = await store.hnswBuildCount[Self.modelID] ?? 0
        #expect(buildsAfter == buildsBefore, "load reconciliation must not perform a bulk rebuild")
    }

    func persistedGraphRows(_ storage: any Storage) async throws -> [StorageRow] {
        try await storage.rowStore.query(
            table: "hnsw_graph",
            where: .eq(Column(table: "hnsw_graph", name: "model_id"), .text(Self.modelID)),
            orderBy: [
                OrderClause(column: Column(table: "hnsw_graph", name: "node_idx"), direction: .ascending),
                OrderClause(column: Column(table: "hnsw_graph", name: "layer"), direction: .ascending)
            ], limit: nil, offset: nil)
    }

    func persistedNodeIDs(_ rows: [StorageRow]) -> Set<String> {
        Set(rows.compactMap { row in
            guard case let .text(id)? = row["node_id"] else { return nil }
            return id
        })
    }
}

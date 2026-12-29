// BatchFloatResidentInstallGuardTests+Fixtures.swift
//
// The fixtures of BatchFloatResidentInstallGuardTests (BatchFloatResidentInstallGuardTests.swift).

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

extension BatchFloatResidentInstallGuardTests {
    static let modelID = "hnsw-install-guard-model"
    static let filedAt = Date(timeIntervalSince1970: 1_700_000_000)

    /// Seed 20 float rows under threshold 10, rebuild so a graph is resident
    /// and persisted, and return the store with every seeded vector by item id.
    func seed() async throws -> (any Storage, VectorStore, [String: [Float]]) {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL("hnsw-install-guard", "sqlite3"), busyTimeout: 5.0),
            residencyHint: .ramResident))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage, hnswThreshold: 10)
        var rng = SplitMix64(state: 0x0330_2026_1022_B13D)
        var vectors: [String: [Float]] = [:]
        for i in 0..<20 {
            let v = signedUnitVector(dim: 8, rng: &rng)
            vectors["item-\(i)"] = v
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0, payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        }
        try await store.rebuildHNSWIndex(for: Self.modelID)
        #expect(await store.hnswIndexResident(for: Self.modelID),
            "setup: the rebuild must leave a graph resident")
        #expect(try await store.hnswGraphRowCount(for: Self.modelID) > 0,
            "setup: the rebuild must persist a topology")
        return (storage, store, vectors)
    }

    /// A vector absent from the seeded corpus, written by the interleave.
    func freshVector() -> [Float] {
        var rng = SplitMix64(state: 0x0330_F00D_2026_1022)
        return signedUnitVector(dim: 8, rng: &rng)
    }
}

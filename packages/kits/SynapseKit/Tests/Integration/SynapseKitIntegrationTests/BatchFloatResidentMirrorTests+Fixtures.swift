// BatchFloatResidentMirrorTests+Fixtures.swift
//
// The fixtures of BatchFloatResidentMirrorTests (BatchFloatResidentMirrorTests.swift).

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

extension BatchFloatResidentMirrorTests {
    static let modelID = "write-mirror-model"
    static let count = 20    // > threshold (10)
    static let filedAt = Date(timeIntervalSince1970: 1_700_000_000)
    /// The key every write goes to.
    static let key = "item-3"

    private func freshVector(_ seed: UInt64) -> [Float] {
        var rng = SplitMix64(state: seed)
        return signedUnitVector(dim: 8, rng: &rng)
    }

    /// The two vectors the interleaved writes put at the key: A first, B second.
    var vectorA: [Float] { freshVector(0x0352_A000_2026_1022) }
    var vectorB: [Float] { freshVector(0x0352_B000_2026_1022) }

    /// Seed `count` float rows under threshold 10, rebuild so a graph is
    /// resident and persisted, and run one query so the exact float index is
    /// resident beside it.
    func seedGraph() async throws -> (any Storage, VectorStore, [String: [Float]]) {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL("write-mirror", "sqlite3"), busyTimeout: 5.0),
            residencyHint: .ramResident))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let ledger = ResidentMemoryLedger(budget: .unbounded, physicalMemoryBytes: 0)
        let store = VectorStore(storage: storage, hnswThreshold: 10, residentMemoryLedger: ledger)
        var rng = SplitMix64(state: 0x0352_2026_1022_B13D)
        var vectors: [String: [Float]] = [:]
        for i in 0..<Self.count {
            let v = signedUnitVector(dim: 8, rng: &rng)
            vectors["item-\(i)"] = v
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0, payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        }
        try await store.rebuildHNSWIndex(for: Self.modelID)
        _ = try await store.findNearestFloat(probe: vectors["item-0"]!, modelID: Self.modelID, limit: 5)
        #expect(await store.hnswIndexResident(for: Self.modelID), "setup: the rebuild must leave a graph resident")
        #expect(await store.floatIndexResident(for: Self.modelID), "setup: the query must build the float index")
        return (storage, store, vectors)
    }

    /// The table holds B at the key, and under `metric` the float lane serves
    /// B at the key and nothing of A there.
    func expectServesB(_ store: VectorStore, metric: FloatMetric, _ context: String) async throws {
        let stored = try await store.getPayload(itemID: Self.key, vectorIndex: 0, modelID: Self.modelID)
        #expect(stored?.bytes == VectorPayload(floats: vectorB).bytes, "\(context): the table must hold B, the last commit")
        let own = try await store.findNearestFloat(probe: vectorB, modelID: Self.modelID, limit: 5, metric: metric)
        #expect(own.first?.itemID == Self.key && own.first?.distance == 0,
            "\(context): B must be served at the key; got \(own.map { ($0.itemID, $0.distance) })")
        let stale = try await store.findNearestFloat(probe: vectorA, modelID: Self.modelID, limit: Self.count, metric: metric)
        #expect(!stale.contains { $0.itemID == Self.key && $0.distance == 0 },
            "\(context): A, the overwritten write, must not be served at the key; got \(stale.map { ($0.itemID, $0.distance) })")
    }
}

// HNSWInstallGuardTests+Fixtures.swift
//
// The corpus, storage and float-lane fixtures of HNSWInstallGuardTests. The suite: HNSWInstallGuardTests.swift.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWInstallGuardTests {
    static let modelID = "hnsw-install-guard-model"

    private static let dim = 8

    static let count = 20    // > threshold (10)

    static let threshold: UInt32 = 10

    static let filedAt = Date(timeIntervalSince1970: 1_700_000_000)

    func randomVector(rng: inout SplitMix64IG) -> [Float] {
        var v = (0..<Self.dim).map { _ in rng.nextFloat() }
        let norm = v.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
        guard norm > 0 else { return v }
        for i in v.indices { v[i] /= norm }
        return v
    }

    /// Open a fresh SQLiteStorage at a scratch path and migrate the VectorStore schema.
    func openStorage() async throws -> any Storage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL("hnsw-install-guard", "sqlite3"), busyTimeout: 5.0),
            residencyHint: .ramResident))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return storage
    }

    /// Write the `count` seeded float rows into `store` and return every
    /// seeded vector by item id.
    func writeCorpus(into store: VectorStore) async throws -> [String: [Float]] {
        var rng = SplitMix64IG(state: 0x0330_2026_1022_B13D)
        var vectors: [String: [Float]] = [:]
        for i in 0..<Self.count {
            let v = randomVector(rng: &rng)
            vectors["item-\(i)"] = v
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0, payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        }
        return vectors
    }

    /// Seed `count` float rows, rebuild so a graph is resident and persisted,
    /// and return the store with every seeded vector by item id.
    func seed() async throws -> (any Storage, VectorStore, [String: [Float]]) {
        let storage = try await openStorage()
        let store = VectorStore(storage: storage, hnswThreshold: Self.threshold)
        let vectors = try await writeCorpus(into: store)
        try await store.rebuildHNSWIndex(for: Self.modelID)
        #expect(await store.hnswIndexResident(for: Self.modelID),
            "setup: the rebuild must leave a graph resident")
        #expect(try await store.hnswGraphRowCount(for: Self.modelID) > 0,
            "setup: the rebuild must persist a topology")
        return (storage, store, vectors)
    }

    /// A vector absent from the seeded corpus, written by the interleave.
    func freshVector() -> [Float] {
        var rng = SplitMix64IG(state: 0x0330_F00D_2026_1022)
        return randomVector(rng: &rng)
    }

    /// The query answered from the HNSW graph: one resident, stamped with
    /// the serving generation, which this query recorded as served.
    func expectServedFromGraph(_ store: VectorStore, _ context: String) async throws {
        let servingGen = try await store.servingGeneration(for: Self.modelID)
        #expect(await store.hnswIndexResident(for: Self.modelID),
            "\(context): the query must run on the HNSW path, a graph resident")
        #expect(await store.lastServedGraphGeneration(for: Self.modelID) == servingGen,
            "\(context): the resident graph must carry the serving generation it answered with")
    }

    static let laneA = "generation-lane-a"

    static let laneB = "generation-lane-b"

    static let laneC = "generation-lane-c"

    static let laneProbe: [Float] = [1, 0, 0, 0, 0, 0, 0, 0]

    /// Seed and build a small exact float lane for each model.
    func buildLanes(_ models: [String], in store: VectorStore) async throws {
        for model in models {
            try await store.addPayload(
                itemID: "old-\(model)", vectorIndex: 0, payload: VectorPayload(floats: Self.laneProbe),
                modelID: model, modelVersion: "1", filedAt: Self.filedAt)
            _ = try await store.findNearestFloat(probe: Self.laneProbe, modelID: model, limit: 10)
            #expect(await store.floatIndexResident(for: model), "setup: \(model) has an exact lane")
        }
    }

    /// Stage distinct rows in the named models' shadow generations.
    func stageLanes(_ models: [String], in store: VectorStore) async throws {
        _ = try await store.beginShadowGeneration(modelIDs: models)
        let rows = models.map { model in
            VectorPayloadInput(
                itemID: "new-\(model)", vectorIndex: 0,
                payload: VectorPayload(floats: [0, 1, 0, 0, 0, 0, 0, 0]),
                modelID: model, modelVersion: "2", filedAt: Self.filedAt)
        }
        try await store.addPayloads(rows)
    }
}

// WriteMirrorOrderTests+Seeding.swift
//
// The corpus, graph, exact-index and binary seeds, the interleaved writes and the served-B
// expectations of WriteMirrorOrderTests (WriteMirrorOrderTests.swift).

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension WriteMirrorOrderTests {
    /// Seed `count` float rows under `threshold`; return the store and every
    /// seeded vector by item id.
    private func seedCorpus(threshold: UInt32) async throws -> (any Storage, VectorStore, [String: [Float]]) {
        let (storage, store) = try await openStore(threshold: threshold)
        var rng = SplitMix64WM(state: 0x0352_2026_1022_B13D)
        var vectors: [String: [Float]] = [:]
        for i in 0..<Self.count {
            let v = randomVector(rng: &rng)
            vectors["item-\(i)"] = v
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0, payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        }
        return (storage, store, vectors)
    }

    /// Seed the float rows, rebuild so a graph is resident and persisted, and
    /// run one query so the exact float index is resident beside it.
    func seedGraph() async throws -> (any Storage, VectorStore, [String: [Float]]) {
        let (storage, store, vectors) = try await seedCorpus(threshold: Self.threshold)
        try await store.rebuildHNSWIndex(for: Self.modelID)
        _ = try await store.findNearestFloat(probe: vectors["item-0"]!, modelID: Self.modelID, limit: 5)
        #expect(await store.hnswIndexResident(for: Self.modelID), "setup: the rebuild must leave a graph resident")
        #expect(await store.floatIndexResident(for: Self.modelID), "setup: the query must build the float index")
        return (storage, store, vectors)
    }

    /// Seed the float rows under `exactThreshold` and run one query so the
    /// exact float index is resident.
    func seedExact() async throws -> (any Storage, VectorStore, [String: [Float]]) {
        let (storage, store, vectors) = try await seedCorpus(threshold: Self.exactThreshold)
        _ = try await store.findNearestFloat(probe: vectors["item-0"]!, modelID: Self.modelID, limit: 5)
        #expect(await store.floatIndexResident(for: Self.modelID), "setup: the query must build the exact index")
        return (storage, store, vectors)
    }

    /// Seed `binaryCount` binary rows and run one query so the binary index is
    /// built and serves the key.
    func seedBinary() async throws -> (any Storage, VectorStore) {
        let (storage, store) = try await openStore(threshold: Self.threshold)
        for i in 0..<Self.binaryCount {
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0, payload: VectorPayload(engram: Self.engram(i)),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        }
        let hits = try await store.findNearest(probe: Self.engram(3), modelID: Self.modelID, limit: Self.binaryCount)
        #expect(hits.first?.itemID == Self.key && hits.first?.distance == 0,
            "setup: the binary index must serve the key; got \(hits.map(\.itemID))")
        return (storage, store)
    }

    /// Write A at the key with the `.committed` seam armed to write B there:
    /// A commits, B commits and runs its mirror, then A's mirror runs. Both
    /// writes have returned when this does.
    func writeInterleaved(_ store: VectorStore) async throws {
        let b = vectorB
        await store._armWriteMirrorInterleave(at: .committed) { s in
            try await s.addPayload(
                itemID: Self.key, vectorIndex: 0, payload: VectorPayload(floats: b),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        }
        try await store.addPayload(
            itemID: Self.key, vectorIndex: 0, payload: VectorPayload(floats: vectorA),
            modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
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

    /// The query answered from the HNSW graph at the serving generation.
    func expectServedFromGraph(_ store: VectorStore, _ context: String) async throws {
        let servingGen = try await store.servingGeneration(for: Self.modelID)
        #expect(await store.hnswIndexResident(for: Self.modelID),
            "\(context): the query must run on the HNSW path, a graph resident")
        #expect(await store.lastServedGraphGeneration(for: Self.modelID) == servingGen,
            "\(context): the resident graph must carry the serving generation it answered with")
    }
}

// HNSWPersistenceTests+Fixtures.swift
//
// RNG, storage, topology and hit fixtures of HNSWPersistenceTests
// (HNSWPersistenceTests.swift).

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWPersistenceTests {
    // Reuse the SplitMix64 RNG from the HNSW suite (same algorithm, same seed space).
    func makeRNG(seed: UInt64 = 0xABCDEF01_23456789) -> SplitMix64HP {
        SplitMix64HP(state: seed)
    }

    func randomVector(dim: Int, rng: inout SplitMix64HP) -> [Float] {
        var v = (0..<dim).map { _ in rng.nextFloat() }
        let norm = v.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
        guard norm > 0 else { return v }
        for i in v.indices { v[i] /= norm }
        return v
    }

    /// Exact cosine-nearest top-k from a corpus (oracle).
    func bruteForce(probe: [Float], corpus: [(id: String, v: [Float])], k: Int) -> [String] {
        func cosDist(_ a: [Float], _ b: [Float]) -> Float {
            var dot: Float = 0, na: Float = 0, nb: Float = 0
            for i in 0..<a.count { dot += a[i]*b[i]; na += a[i]*a[i]; nb += b[i]*b[i] }
            let d = na.squareRoot() * nb.squareRoot()
            guard d > 0 else { return 1.0 }
            return 1.0 - max(-1.0, min(1.0, dot / d))
        }
        return corpus
            .sorted { cosDist(probe, $0.v) < cosDist(probe, $1.v) }
            .prefix(k)
            .map(\.id)
    }

    /// Open a fresh SQLiteStorage at `url` and migrate the VectorStore schema.
    func openStorage(at url: URL) async throws -> any Storage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0),
            residencyHint: .ramResident))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return storage
    }

    // MARK: - Load membership reconciliation

    func seedPersistedTopology(at url: URL) async throws -> (any Storage, VectorStore) {
        let storage = try await openStorage(at: url)
        let store = VectorStore(storage: storage, hnswThreshold: Self.threshold)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var rng = makeRNG()
        for i in 0..<Self.count {
            try await store.addPayload(
                itemID: "item-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: randomVector(dim: Self.dim, rng: &rng)),
                modelID: Self.modelID, modelVersion: "1", filedAt: now)
        }
        try await store.rebuildHNSWIndex(for: Self.modelID)
        try await store.flush()
        #expect(try await store.hnswGraphRowCount(for: Self.modelID) > 0,
            "setup must persist a topology before new rows are written")
        return (storage, store)
    }

    func membershipInputs() -> [VectorPayloadInput] {
        var rng = makeRNG(seed: 0x1610_2026_1020_ABCD)
        let now = Date(timeIntervalSince1970: 1_700_000_001)
        return (0..<4).map { i in
            VectorPayloadInput(
                itemID: "added-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: randomVector(dim: Self.dim, rng: &rng)),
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

// MARK: - SplitMix64HP (local copy to avoid cross-suite symbol collision)

/// SplitMix64 RNG for reproducible vector generation.
/// Named SplitMix64HP to avoid name collision with the HNSWIndexTests version.
struct SplitMix64HP {
    var state: UInt64

    mutating func next() -> UInt64 {
        state &+= 0x9e3779b97f4a7c15
        var z = state
        z = (z ^ (z >> 30)) &* 0xbf58476d1ce4e5b9
        z = (z ^ (z >> 27)) &* 0x94d049bb133111eb
        return z ^ (z >> 31)
    }

    /// Uniform Float in [-1, 1].
    mutating func nextFloat() -> Float {
        let bits = UInt32(truncatingIfNeeded: next() >> 33)
        let f = Float(bits) / Float(UInt32.max)
        return f * 2.0 - 1.0
    }
}

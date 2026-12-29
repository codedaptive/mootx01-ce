// ShadowSwapTests+Fixtures.swift: the suite's helpers and its PRNG.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    func makeRNG(seed: UInt64) -> SplitMix64SS { SplitMix64SS(state: seed) }

    /// Unit-normalised random float vector.
    func randomVector(dim: Int, rng: inout SplitMix64SS) -> [Float] {
        var v = (0..<dim).map { _ in rng.nextFloat() }
        let norm = v.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
        guard norm > 0 else { return v }
        for i in v.indices { v[i] /= norm }
        return v
    }

    /// Open a fresh SQLite storage and apply the VectorStore schema.
    func openStorage(at url: URL) async throws -> any Storage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return storage
    }

    // MARK: - Shared setup helpers

    /// Populate `store` with `count` float vectors for `modelID`.
    /// Returns (itemIDs, vectors) in insertion order.
    @discardableResult
    func populateServing(
        store: VectorStore,
        modelID: String,
        count: Int,
        rng: inout SplitMix64SS,
        prefix: String = "item"
    ) async throws -> [(id: String, v: [Float])] {
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        var corpus: [(id: String, v: [Float])] = []
        for i in 0..<count {
            let v = randomVector(dim: Self.dim, rng: &rng)
            let id = "\(prefix)-\(i)"
            corpus.append((id: id, v: v))
            try await store.addPayload(
                itemID: id, vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: modelID, modelVersion: "1",
                filedAt: now
            )
        }
        return corpus
    }

    /// A real-SQLite store over the fault decorator, with the schema applied.
    func openFaultStorage(_ name: String) async throws -> FaultStorage {
        let backing = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .sqlite(url: scratchURL(name, "sqlite3"), busyTimeout: 5.0)))
        let storage = FaultStorage(backing: backing)
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return storage
    }

    /// A random engram drawn from `rng`, for the binary lane.
    func randomEngram(rng: inout SplitMix64SS) -> Engram {
        Engram(blocks: rng.next(), rng.next(), rng.next(), rng.next())
    }

    /// The ids of the `k` rows of `rows` nearest `probe` under cosine, ranked
    /// from the rows' own vectors, so the exact path's answer is checked
    /// against an independent ranking and not against another store query. The
    /// rows are random unit vectors, so no two of the top `k` tie.
    func exactCosineTop(_ rows: [(id: String, v: [Float])], _ probe: [Float], _ k: Int) -> [String] {
        func norm(_ v: [Float]) -> Float {
            let sumSquares: Float = v.reduce(Float(0)) { (acc: Float, x: Float) -> Float in acc + x * x }
            return sumSquares.squareRoot()
        }
        func cosine(_ v: [Float]) -> Float {
            let dot: Float = zip(v, probe).reduce(Float(0)) { (acc: Float, p: (Float, Float)) -> Float in acc + p.0 * p.1 }
            return dot / (norm(v) * norm(probe))
        }
        let scored: [(id: String, score: Float)] = rows.map {
            (row: (id: String, v: [Float])) -> (id: String, score: Float) in
            (id: row.id, score: cosine(row.v))
        }
        let ranked: [(id: String, score: Float)] = scored.sorted {
            (a: (id: String, score: Float), b: (id: String, score: Float)) -> Bool in
            if a.score != b.score { return a.score > b.score }
            return a.id < b.id
        }
        return ranked.prefix(k).map(\.id)
    }
}

// MARK: - SplitMix64SS (local copy to avoid cross-suite symbol collision)

/// SplitMix64 PRNG — same algorithm used in HNSWIndexTests and HNSWPersistenceTests.
/// Suffix "SS" (ShadowSwap) avoids a name collision with the copies in other suites.
struct SplitMix64SS: Sendable {
    var state: UInt64

    mutating func next() -> UInt64 {
        state &+= 0x9e37_79b9_7f4a_7c15
        var z = state
        z = (z ^ (z >> 30)) &* 0xbf58_476d_1ce4_e5b9
        z = (z ^ (z >> 27)) &* 0x94d0_49bb_1331_11eb
        return z ^ (z >> 31)
    }

    mutating func nextFloat() -> Float {
        // Map the high 23 bits into [0, 1).
        Float(next() >> 41) / Float(1 << 23)
    }
}

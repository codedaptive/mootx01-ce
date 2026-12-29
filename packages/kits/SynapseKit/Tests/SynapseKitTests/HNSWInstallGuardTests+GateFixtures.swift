// HNSWInstallGuardTests+GateFixtures.swift
//
// Fixtures of gates 5, 6, 7 and 13: the shadow batch input, the exact-build seed
// and checks, and the exact cosine top hits. The suite: HNSWInstallGuardTests.swift.

import Testing
import Foundation
import Synchronization
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension HNSWInstallGuardTests {
    // MARK: - Gate 5: a shadow batch keeps the serving lanes resident

    /// One float row of the model at vector index 0, written while the
    /// model's shadow generation is building, so it lands in the shadow.
    static func shadowInput(_ itemID: String, _ vector: [Float]) -> VectorPayloadInput {
        VectorPayloadInput(
            itemID: itemID, vectorIndex: 0, payload: VectorPayload(floats: vector),
            modelID: modelID, modelVersion: "2", filedAt: filedAt.addingTimeInterval(1))
    }

    // MARK: - Gates 6 and 7: the exact float-index build

    /// An HNSW threshold no query in gates 6 and 7 reaches, so every query
    /// takes the exact float index under any metric.
    static let exactThreshold: UInt32 = 1_000

    /// Seed `count` float rows under `exactThreshold`, with no rebuild and no
    /// query, so no exact index is resident yet. The store charges a private
    /// ledger, returned so a gate can read what the build left on it.
    func seedExact() async throws -> (any Storage, VectorStore, ResidentMemoryLedger, [String: [Float]]) {
        let storage = try await openStorage()
        let ledger = ResidentMemoryLedger(budget: .unbounded, physicalMemoryBytes: 0)
        let store = VectorStore(
            storage: storage, hnswThreshold: Self.exactThreshold, residentMemoryLedger: ledger)
        let vectors = try await writeCorpus(into: store)
        #expect(!(await store.floatIndexResident(for: Self.modelID)),
            "setup: no query has built the exact index yet")
        return (storage, store, ledger, vectors)
    }

    /// The exact build the interleave overtook installed no index and left no
    /// charge on the ledger, so the query that ran it answered from the table scan.
    func expectExactBuildAbandoned(
        _ store: VectorStore, _ ledger: ResidentMemoryLedger, _ context: String
    ) async {
        #expect(!(await store.floatIndexResident(for: Self.modelID)),
            "\(context): the build a write or delete overtook must not install its index")
        #expect(ledger.reservedBytes == 0,
            "\(context): the abandoned build must leave no charge on the ledger; got \(ledger.reservedBytes)")
    }

    /// A delete between the exact build's table read and its install, then a
    /// query under `metric`: the deleted row is not served.
    func expectExactBuildDropsInterleavedDelete(metric: FloatMetric, context: String) async throws {
        let (storage, store, ledger, vectors) = try await seedExact()
        let deleted = "item-7"
        await store._armHNSWInstallInterleave(at: .exactBuild) { s in
            try await s.deleteVector(itemID: deleted, modelID: Self.modelID)
        }
        // The first query runs the build and its interleaved delete.
        _ = try await store.findNearestFloat(
            probe: vectors["item-0"]!, modelID: Self.modelID, limit: 5, metric: metric)
        await expectExactBuildAbandoned(store, ledger, context)

        let hits = try await store.findNearestFloat(
            probe: vectors[deleted]!, modelID: Self.modelID, limit: Self.count, metric: metric)
        #expect(!hits.isEmpty, "\(context): the live rows must still answer")
        #expect(!hits.contains { $0.itemID == deleted },
            "the row deleted before the install must not be served; got \(hits.map(\.itemID))")
        #expect(await store.floatIndexResident(for: Self.modelID),
            "\(context): the next query must build the exact index")
        await storage.close()
    }

    // MARK: - Gate 13: a load installs nothing across a publish flip

    /// The ids of the `k` seeded rows nearest `probe` under cosine, computed
    /// from the seeded vectors alone, so the exact path's answer is checked
    /// against an independent ranking and not against another store query. The
    /// seeded rows are random unit vectors, so no two of the top `k` tie.
    func exactCosineTop(_ vectors: [String: [Float]], _ probe: [Float], _ k: Int) -> [String] {
        func norm(_ v: [Float]) -> Float {
            let sumSquares: Float = v.reduce(Float(0)) { (acc: Float, x: Float) -> Float in acc + x * x }
            return sumSquares.squareRoot()
        }
        func cosine(_ v: [Float]) -> Float {
            let dot: Float = zip(v, probe).reduce(Float(0)) { (acc: Float, p: (Float, Float)) -> Float in acc + p.0 * p.1 }
            return dot / (norm(v) * norm(probe))
        }
        let scored: [(id: String, score: Float)] = vectors.map {
            (entry: (key: String, value: [Float])) -> (id: String, score: Float) in
            (id: entry.key, score: cosine(entry.value))
        }
        let ranked: [(id: String, score: Float)] = scored.sorted {
            (a: (id: String, score: Float), b: (id: String, score: Float)) -> Bool in
            if a.score != b.score { return a.score > b.score }
            return a.id < b.id
        }
        return ranked.prefix(k).map(\.id)
    }
}

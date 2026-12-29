// WriteMirrorOrderTests+Fixtures.swift
//
// The vectors, engrams, storage and the retire expectations of WriteMirrorOrderTests
// (WriteMirrorOrderTests.swift).

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension WriteMirrorOrderTests {
    func randomVector(rng: inout SplitMix64WM) -> [Float] {
        var v = (0..<Self.dim).map { _ in rng.nextFloat() }
        let norm = v.reduce(Float(0)) { $0 + $1 * $1 }.squareRoot()
        guard norm > 0 else { return v }
        for i in v.indices { v[i] /= norm }
        return v
    }

    /// A vector absent from the seeded corpus.
    private func freshVector(_ seed: UInt64) -> [Float] {
        var rng = SplitMix64WM(state: seed)
        return randomVector(rng: &rng)
    }

    /// The two vectors the interleaved writes put at the key: A first, B second.
    var vectorA: [Float] { freshVector(0x0352_A000_2026_1022) }

    var vectorB: [Float] { freshVector(0x0352_B000_2026_1022) }

    /// The engram the binary rows carry at item `i`.
    static func engram(_ i: Int) -> Engram {
        let s = UInt64(i + 1) &* 0x9E37_79B9_7F4A_7C15
        return Engram(blocks: s, s &* 3, s &* 5, s &* 7)
    }

    /// Open a fresh SQLiteStorage at a scratch path and migrate the VectorStore schema.
    private func openStorage() async throws -> any Storage {
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: scratchURL("write-mirror", "sqlite3"), busyTimeout: 5.0),
            residencyHint: .ramResident))
        try await storage.open(schema: VectorStore.schemaDeclaration)
        return storage
    }

    /// A store over fresh storage under `threshold`, charging a private ledger.
    func openStore(threshold: UInt32) async throws -> (any Storage, VectorStore) {
        let storage = try await openStorage()
        let ledger = ResidentMemoryLedger(budget: .unbounded, physicalMemoryBytes: 0)
        return (storage, VectorStore(storage: storage, hnswThreshold: threshold, residentMemoryLedger: ledger))
    }

    /// The float the key held before a binary write replaced it is not
    /// served under cosine or L2, and the write moved the model's membership
    /// epoch. Above the HNSW threshold cosine takes the graph and L2 the
    /// exact index; below it both take the exact index.
    func expectFloatRetired(
        _ store: VectorStore, old: [Float], stamp: VectorStore.HNSWMembershipStamp, _ context: String
    ) async throws {
        #expect(await store._hnswMembershipStamp(for: Self.modelID) != stamp,
            "\(context): the change of kind must move the membership epoch")
        for metric in [FloatMetric.cosine, .l2] {
            let hits = try await store.findNearestFloat(probe: old, modelID: Self.modelID, limit: Self.count, metric: metric)
            #expect(!hits.isEmpty, "\(context): the live float rows must still answer")
            #expect(!hits.contains { $0.itemID == Self.key },
                "\(context): the float the binary write replaced must not be served (\(metric)); got \(hits.map(\.itemID))")
        }
    }

    /// The engram the key held before a float write replaced it is not
    /// served by the binary index, and the write moved the membership epoch.
    func expectBinaryRetired(
        _ store: VectorStore, stamp: VectorStore.HNSWMembershipStamp, _ context: String
    ) async throws {
        #expect(await store._hnswMembershipStamp(for: Self.modelID) != stamp,
            "\(context): the change of kind must move the membership epoch")
        let hits = try await store.findNearest(probe: Self.engram(3), modelID: Self.modelID, limit: Self.binaryCount)
        #expect(!hits.isEmpty, "\(context): the live binary rows must still answer")
        #expect(!hits.contains { $0.itemID == Self.key },
            "\(context): the engram the float write replaced must not be served; got \(hits.map(\.itemID))")
    }
}

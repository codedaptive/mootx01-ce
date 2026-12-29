// HCBEntryPointRepairTests.swift
//
// HNSW entry-point repair after a tombstone or an upsert.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Suite: entry-point repair

/// HNSWIndex must call repairEntryPoint() immediately after tombstoning an existing
/// node via tombstone() or insert()-upsert, so search never enters at a dead seed.
@Suite("HNSW entry-point repair after tombstone", .scratchDirectory)
struct HCBEntryPointRepairTests {
    private static let modelID = "hcb-model"

    /// Tombstone each node in sequence; after each operation, search must
    /// return only live nodes (non-empty until the last node is tombstoned).
    ///
    /// With three nodes (a, b, c), one of them is always the current entry point.
    /// The sequence: tombstone(a) → must return {b, c}; tombstone(b) → must return {c};
    /// tombstone(c) → must return {}.
    ///
    /// repairEntryPoint() runs immediately after each tombstone and promotes the best
    /// remaining live node to entry point, so search always starts from a valid seed.
    @Test("tombstone sequence never suppresses recall of live nodes")
    func tombstoneSequenceNeverSuppressesRecall() async throws {
        let idx = HNSWIndex(seed: 42)

        // Insert three well-separated unit vectors.
        // Inserting in this order, "a" is the first node (index 0) and will be
        // the entry point if it receives the highest level (common with small graphs).
        await idx.insert(itemID: "a", modelID: Self.modelID, vector: [1, 0, 0])
        await idx.insert(itemID: "b", modelID: Self.modelID, vector: [0, 1, 0])
        await idx.insert(itemID: "c", modelID: Self.modelID, vector: [0, 0, 1])

        // Verify baseline: all three nodes are live and searchable.
        let baseline = try await idx.search(probe: [1, 0, 0], modelID: Self.modelID, k: 3)
        #expect(baseline.count >= 1, "baseline: search must return at least one result before any tombstone")

        // ── Tombstone "a" — "b" and "c" must remain reachable ─────────────────
        await idx.tombstone(itemID: "a")
        let r1 = try await idx.search(probe: [0, 1, 0], modelID: Self.modelID, k: 3)
        #expect(!r1.isEmpty,
            "after tombstoning 'a', live nodes must still be reachable; entry-point repair must have promoted a live seed")
        #expect(!r1.map(\.itemID).contains("a"),
            "tombstoned 'a' must not appear in search results")

        // ── Tombstone "b" — only "c" remains ──────────────────────────────────
        await idx.tombstone(itemID: "b")
        let r2 = try await idx.search(probe: [0, 0, 1], modelID: Self.modelID, k: 3)
        #expect(!r2.isEmpty,
            "after tombstoning 'a' and 'b', 'c' must still be reachable")
        #expect(r2.map(\.itemID) == ["c"],
            "only 'c' is live — it must be the sole result")

        // ── Tombstone "c" — no live nodes remain ──────────────────────────────
        await idx.tombstone(itemID: "c")
        let r3 = try await idx.search(probe: [0, 0, 1], modelID: Self.modelID, k: 3)
        #expect(r3.isEmpty, "all nodes tombstoned — search must return empty")
    }

    /// Upsert (insert for an existing itemID) does not suppress recall.
    ///
    /// insert() tombstones the existing node when the itemID is already in the graph.
    /// At least one upsert in the sequence will tombstone the current entry point.
    /// insert() calls repairEntryPoint() right after the tombstone, so a live entry
    /// point is always present.
    @Test("upsert (insert for existing itemID) does not suppress recall")
    func upsertDoesNotSuppressRecall() async throws {
        let idx = HNSWIndex(seed: 42)

        await idx.insert(itemID: "a", modelID: Self.modelID, vector: [1, 0, 0])
        await idx.insert(itemID: "b", modelID: Self.modelID, vector: [0, 1, 0])
        await idx.insert(itemID: "c", modelID: Self.modelID, vector: [0, 0, 1])

        // Upsert each item with a new vector. One of these upserts tombstones
        // the current entry point. The search after each upsert MUST be non-empty
        // because liveCount is always > 0 (the upserted item becomes a new live node).
        let upsertVectors: [(String, [Float])] = [
            ("a", [-1,  0,  0]),
            ("b", [ 0, -1,  0]),
            ("c", [ 0,  0, -1]),
        ]

        for (id, vec) in upsertVectors {
            await idx.insert(itemID: id, modelID: Self.modelID, vector: vec)
            let lc = await idx.liveCount
            #expect(lc >= 1, "invariant: liveCount must be ≥ 1 after upserting \(id)")

            let results = try await idx.search(probe: [1, 0, 0], modelID: Self.modelID, k: 3)
            #expect(!results.isEmpty,
                "after upserting '\(id)', search must return non-empty results — entry-point repair must have maintained a live seed")
        }
    }
}

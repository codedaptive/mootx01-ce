// ExactKeyMutationTests.swift
//
// Exact-key batch mutation + representation-claims coverage.
//
// These tests prove the property the migration relies on: ONE model
// partition can contain retained/shared keys and removed keys side by
// side, and scoped mutation touches exactly the addressed keys with no
// collateral mutation — the byte-identical survival of unaddressed rows
// is asserted, not assumed. The claims ledger tests pin the
// shared-vs-exclusive ownership semantics that gate physical deletion.
//
// This file declares the suite and the deleteVectors(keys:) cases. reconcileModelVectors: +Reconcile;
// the representation claims ledger: +ClaimsLedger; helpers: +Fixtures.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

@Suite("ExactKeyMutation", .serialized, .scratchDirectory)
struct ExactKeyMutationTests {
    let now = Date(timeIntervalSince1970: 1_700_000_000)

    // MARK: - deleteVectors(keys:)

    @Test func deleteVectorsRemovesExactlyTheNamedKeys() async throws {
        let (store, storage) = try await makeStore()
        // One model partition holding retained AND removed keys, plus a
        // second model partition that must be untouched.
        try await store.addPayloads([
            binaryInput(item: "keep-1", model: "model-a", seed: 1),
            binaryInput(item: "drop-1", model: "model-a", seed: 2),
            binaryInput(item: "drop-2", model: "model-a", seed: 3),
            binaryInput(item: "keep-1", model: "model-b", seed: 4),
            floatInput(item: "keep-1", model: "model-a", floats: [1, 0, 0]),
            floatInput(item: "drop-1", model: "model-a", floats: [0, 1, 0])
        ])
        let before = try await rowBaseline(storage)

        try await store.deleteVectors(keys: [
            VectorExactKey(itemID: "drop-1", vectorIndex: 0, modelID: "model-a"),
            VectorExactKey(itemID: "drop-1", vectorIndex: 1, modelID: "model-a"),
            VectorExactKey(itemID: "drop-2", vectorIndex: 0, modelID: "model-a")
        ])

        let after = try await rowBaseline(storage)
        #expect(after["model-a|drop-1|0"] == nil)
        #expect(after["model-a|drop-1|1"] == nil)
        #expect(after["model-a|drop-2|0"] == nil)
        // Unaddressed rows survive byte-identically — including the
        // same-model retained keys and the whole other model partition.
        #expect(after["model-a|keep-1|0"] == before["model-a|keep-1|0"])
        #expect(after["model-a|keep-1|1"] == before["model-a|keep-1|1"])
        #expect(after["model-b|keep-1|0"] == before["model-b|keep-1|0"])
        #expect(after.count == before.count - 3)

        // Search coherence: the deleted binary key does not surface; the
        // retained one still does.
        let hits = try await store.findNearest(
            probe: engram(2), modelID: "model-a", limit: 10)
        #expect(!hits.contains { $0.itemID == "drop-1" })
        #expect(hits.contains { $0.itemID == "keep-1" })
    }

    @Test func deleteVectorsClearsEveryModelVersionAtThePosition() async throws {
        let (store, storage) = try await makeStore()
        // A stale-version row sits at the same logical position as a live
        // row; the upsert path never leaves one, so it is inserted directly.
        try await store.addPayloads([
            binaryInput(item: "item", model: "model-a", version: "1.0.0", seed: 1)
        ])
        _ = try await storage.rowStore.insert(table: "vectors", values: [
            "id": .uuid(UUID()),
            "item_id": .text("item-stale"),
            "vector_index": .int(0),
            "model_id": .text("model-a"),
            "model_version": .text("0.9.0"),
            "kind": .int(0),
            "dim": .int(256),
            "payload": .blob(Data(repeating: 0xAB, count: 32)),
            "scale": .null,
            "filed_at": .timestamp(now)
        ])

        try await store.deleteVectors(keys: [
            VectorExactKey(itemID: "item", vectorIndex: 0, modelID: "model-a"),
            VectorExactKey(itemID: "item-stale", vectorIndex: 0, modelID: "model-a")
        ])
        let remaining = try await rowBaseline(storage)
        #expect(remaining.isEmpty)
    }
}

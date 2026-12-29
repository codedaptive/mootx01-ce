// BatchFloatResidentReconcileTests.swift
//
// Batch float writes against the resident float lanes, over real SQLite with the store's write mirror,
// HNSW install guard, shadow swap and load reconciliation working together. Its tests started in the
// unit suite of the same display name, unchanged. Here: load reconciliation of addPayloads rows.
// Fixtures: BatchFloatResidentReconcileTests+Fixtures.swift. Rust twin pairs by test name:
// rust/tests/hnsw_persistence_tests/ (load_reconcile.rs, reconciled_load.rs).

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

@Suite("HNSW graph persistence across reopen", .scratchDirectory)
struct BatchFloatResidentReconcileTests {
    @Test func loadReconcilesAddPayloadsRows() async throws {
        let (storage, store) = try await seedPersistedTopology(at: scratchURL("hp-membership-batch", "sqlite3"))
        await store.evictFloatIndices()
        let inputs = membershipInputs()
        try await store.addPayloads(inputs)
        try await expectReconciledHits(inputs, store: store)
        await storage.close()
    }

    @Test func reconciledLoadIsDeterministic() async throws {
        let inputs = membershipInputs()
        let (storageA, storeA) = try await seedPersistedTopology(at: scratchURL("hp-membership-determinism-a", "sqlite3"))
        let (storageB, storeB) = try await seedPersistedTopology(at: scratchURL("hp-membership-determinism-b", "sqlite3"))
        let originalA = try await persistedGraphRows(storageA)
        let originalB = try await persistedGraphRows(storageB)
        #expect(originalA.map(\.values) == originalB.map(\.values),
            "setup must provide identical persisted topologies")
        await storeA.evictFloatIndices()
        await storeB.evictFloatIndices()
        try await storeA.addPayloads(inputs)
        try await storeB.addPayloads(Array(inputs.reversed()))
        try await expectReconciledHits(inputs, store: storeA)
        try await expectReconciledHits(inputs, store: storeB)
        try await storeA.flush()
        try await storeB.flush()

        let grownA = try await persistedGraphRows(storageA)
        let grownB = try await persistedGraphRows(storageB)
        #expect(persistedNodeIDs(grownA).count == Self.count + inputs.count,
            "determinism must compare grown graphs, not unchanged stale topologies")
        #expect(grownA.map(\.values) == grownB.map(\.values),
            "identical table content and topology must reconcile to identical persisted graph rows")
        let contentOrder = inputs.sorted {
            let a = fnv1a64($0.payload.bytes), b = fnv1a64($1.payload.bytes)
            return a != b ? a < b : $0.itemID < $1.itemID
        }.map(\.itemID)
        let insertedOrder = grownA.compactMap { row -> String? in
            guard case .int(0)? = row["layer"],
                  case let .text(id)? = row["node_id"], id.hasPrefix("added-") else { return nil }
            return id
        }
        #expect(insertedOrder == contentOrder,
            "reconciled nodes must be inserted in B-13b content-hash/key order")
        await storageA.close()
        await storageB.close()
    }
}

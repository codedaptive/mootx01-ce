// VectorStoreTests+ItemReadsAndUpserts.swift
//
// VectorStoreTests: vectors for one item in filedAt order, delete, the model and version round trip,
// the upsert on one item and model, and a fresh store. The suite: VectorStoreTests.swift; its helpers:
// VectorStoreTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
import IntellectusLib
@testable import SynapseKit

extension VectorStoreTests {
    /// `vectors(forItemID:)` returns all rows for one item in
    /// `filed_at` ASC order.
    @Test func testVectorsForItemReturnsAllOrderedByFiledAtAscending() async throws {
        let store = try await makeStore()
        let e1 = Engram(blocks: 1, 0, 0, 0)
        let e2 = Engram(blocks: 2, 0, 0, 0)
        let e3 = Engram(blocks: 3, 0, 0, 0)
        let t1 = Date(timeIntervalSince1970: 1_700_000_000)
        let t2 = Date(timeIntervalSince1970: 1_700_000_100)
        let t3 = Date(timeIntervalSince1970: 1_700_000_200)

        // Insert out of chronological order to exercise the ORDER BY.
        try await store.addVector(itemID: "drawer-Y", engram: e2,
                            modelID: "mB", modelVersion: "1", filedAt: t2)
        try await store.addVector(itemID: "drawer-Y", engram: e3,
                            modelID: "mC", modelVersion: "1", filedAt: t3)
        try await store.addVector(itemID: "drawer-Y", engram: e1,
                            modelID: "mA", modelVersion: "1", filedAt: t1)

        let all = try await store.vectors(forItemID: "drawer-Y")
        #expect(all.count == 3)
        #expect(all.map(\.engram) == [e1, e2, e3])
        #expect(all.map(\.modelID) == ["mA", "mB", "mC"])
    }

    /// `deleteVector` removes the matching `(itemID, vectorIndex: 0, modelID)`
    /// row via the single-vector API; subsequent fetch returns nil.
    @Test func testDeleteVectorRemovesRow() async throws {
        let store = try await makeStore()
        let engram = Engram(blocks: 0x42, 0, 0, 0)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        try await store.addVector(itemID: "drawer-Z",
                            engram: engram,
                            modelID: "minilm",
                            modelVersion: "1.0.0",
                            filedAt: now)
        try await store.deleteVector(itemID: "drawer-Z", modelID: "minilm")

        let __nil1 = try await store.getVector(itemID: "drawer-Z",
                                          modelID: "minilm")
        #expect(__nil1 == nil)
    }

    /// `modelID` and `modelVersion` round-trip on `vectors(forItemID:)`
    /// — the StoredVector record carries the spec I-4 tagging.
    @Test func testModelAndVersionRoundTrip() async throws {
        let store = try await makeStore()
        let engram = Engram(blocks: 0xAA, 0xBB, 0xCC, 0xDD)
        let now = Date(timeIntervalSince1970: 1_700_000_000)
        try await store.addVector(itemID: "drawer-V",
                            engram: engram,
                            modelID: "minilm-v6",
                            modelVersion: "1.0.0-alpha.3",
                            filedAt: now)

        let rows = try await store.vectors(forItemID: "drawer-V")
        #expect(rows.count == 1)
        #expect(rows[0].itemID == "drawer-V")
        #expect(rows[0].modelID == "minilm-v6")
        #expect(rows[0].modelVersion == "1.0.0-alpha.3")
        #expect(rows[0].engram == engram)
    }

    /// `addVector` twice with the same `(itemID, modelID)` replaces
    /// the prior engram (upsert) — the second engram is what comes
    /// back on fetch, and `vectors(forItemID:)` returns exactly one
    /// row. Exercises the upsert path on the table's UNIQUE key
    /// `(item_id, vector_index, model_id, generation)`.
    @Test func testAddVectorUpsertsOnSameItemAndModel() async throws {
        let store = try await makeStore()
        let first  = Engram(blocks: 1, 2, 3, 4)
        let second = Engram(blocks: 5, 6, 7, 8)
        let t1 = Date(timeIntervalSince1970: 1_700_000_000)
        let t2 = Date(timeIntervalSince1970: 1_700_000_500)

        try await store.addVector(itemID: "drawer-UP",
                            engram: first,
                            modelID: "minilm",
                            modelVersion: "1.0.0",
                            filedAt: t1)
        try await store.addVector(itemID: "drawer-UP",
                            engram: second,
                            modelID: "minilm",
                            modelVersion: "1.0.1",
                            filedAt: t2)

        // The conflict path UPDATEs in place; the stored engram is the
        // most recent one and only one row exists for this item.
        let __r3 = try await store.getVector(itemID: "drawer-UP",
                                            modelID: "minilm")
        #expect(__r3 == second)
        let rows = try await store.vectors(forItemID: "drawer-UP")
        #expect(rows.count == 1)
        #expect(rows[0].engram == second)
        #expect(rows[0].modelVersion == "1.0.1")
    }

    /// Fresh store: `vectors(forItemID:)` for an unknown item
    /// returns the empty array, not nil.
    @Test func testFreshStoreReturnsEmptyForUnknownItem() async throws {
        let store = try await makeStore()
        let rows = try await store.vectors(forItemID: "no-such-item")
        #expect(rows.isEmpty)
    }
}

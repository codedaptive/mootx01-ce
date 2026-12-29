// StoreBlockHandleTests.swift
//
// Every VectorStore block writes through the block's own handle
// (PERSISTENCEKIT_SPEC B-2a), so its rows are in the transaction on every
// backend, PostgreSQL included. `BlockHandleOnlyStorage` refuses a write made
// through the storage's outer row store while a block is open: a block that
// still wrote through `storage.rowStore` fails here.
// The helpers are in StoreBlockHandleTests+Fixtures.swift.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

@Suite("StoreBlockHandleTests", .serialized, .timeLimit(.minutes(1)), .scratchDirectory)
struct StoreBlockHandleTests {

    let now = Date(timeIntervalSince1970: 1_757_000_000)

    @Test("replaceModelVectors, reconcileModelVectors and deleteVectors write through the block's handle")
    func vectorWritesUseTheBlockHandle() async throws {
        let (store, base) = try await makeStore()
        try await store.replaceModelVectors(modelID: "model-a", [input("a"), input("b")])
        #expect(try await vectorRows(base) == 2)
        let result = try await store.reconcileModelVectors(modelID: "model-a", expected: [input("a")])
        #expect(result.removed == 1)
        #expect(try await vectorRows(base) == 1)
        try await store.deleteVectors(keys: [VectorExactKey(itemID: "a", vectorIndex: 0, modelID: "model-a")])
        #expect(try await vectorRows(base) == 0)
    }

    @Test("writeSpanVectors writes through the block's handle")
    func spanWritesUseTheBlockHandle() async throws {
        let (store, base) = try await makeStore()
        let spans = [SpanVectorInput(index: 0, int8: [1, -1, 2, -2], scale: 0.5,
                                     startWord: 0, endWord: 60, contentVersion: "cv-0")]
        try await store.writeSpanVectors(itemID: "item-a", modelID: "minilm-l6-v2-w60",
                                         modelVersion: "r1", spans: spans, filedAt: now)
        #expect(try await vectorRows(base) == 1)
    }

    @Test("publishShadowGeneration writes the registry flip through the block's handle")
    func shadowPublishUsesTheBlockHandle() async throws {
        let (store, base) = try await makeStore()
        let shadow = try await store.beginShadowGeneration(modelIDs: ["model-a"])
        try await store.publishShadowGeneration(modelIDs: ["model-a"])
        let rows = try await base.rowStore.query(table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"), .text("model-a")),
            orderBy: [], limit: 1, offset: nil)
        #expect(rows.first?["serving_generation"] == .int(try #require(shadow["model-a"])))
    }

    @Test("the HNSW graph is persisted through the block's handle")
    func hnswPersistUsesTheBlockHandle() async throws {
        let (store, base) = try await makeStore(hnswThreshold: 2)
        for i in 0..<4 {
            try await store.addPayload(itemID: "item-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: [Float(i), 1, Float(i % 2)]),
                modelID: "model-h", modelVersion: "1", filedAt: now)
        }
        try await store.rebuildHNSWIndex(for: "model-h")
        #expect(try await base.rowStore.count(table: "hnsw_graph", where: nil) > 0)
    }

    /// Asserts: addPayloads(_:into:) given a caller's open transaction writes
    /// every row through that transaction's row store and routes each row by
    /// its model's registry state, read while the block is open. A model with
    /// no shadow lands at serving generation 0; a model with a building shadow
    /// lands at the shadow generation 1. Both rows are visible inside the
    /// block and committed after it, and the shadow row is not served before
    /// publish. The store is fresh, so its generation caches are cold and the
    /// routing comes from the registry, not from this process's own begin.
    @Test("addPayloads into a caller's transaction routes rows to the serving or building-shadow generation")
    func addPayloadsIntoCallerTransactionRoutesByGeneration() async throws {
        let (wrapped, base) = try await seedServingAndShadow()
        let store = VectorStore(storage: wrapped)
        let batch = [input("s1", "model-s", [0.3, 0.2, 0.1]), input("b1", "model-b", [0.3, 0.2, 0.1])]

        let (servingInBlock, shadowInBlock) = try await wrapped.transaction { txn in
            try await store.addPayloads(batch, into: txn.rowStore)
            return (try await generations("s1", in: txn.rowStore),
                    try await generations("b1", in: txn.rowStore))
        }
        #expect(servingInBlock == [0], "Inside the block, model-s's row must be at serving generation 0; got \(servingInBlock)")
        #expect(shadowInBlock == [1], "Inside the block, model-b's row must be at shadow generation 1; got \(shadowInBlock)")

        #expect(try await generations("s1", in: base.rowStore) == [0], "Committed model-s row must be at generation 0")
        #expect(try await generations("b1", in: base.rowStore) == [1], "Committed model-b row must be at generation 1")

        let served = try await store.findNearestFloat(probe: [0.3, 0.2, 0.1], modelID: "model-s", limit: 10)
        #expect(Set(served.map(\.itemID)) == ["s0", "s1"], "model-s must serve s0 and the new s1; got \(served.map(\.itemID))")
        let unpublished = try await store.findNearestFloat(probe: [0.3, 0.2, 0.1], modelID: "model-b", limit: 10)
        #expect(unpublished.map(\.itemID) == ["b0"], "Before publish, model-b must serve only b0; got \(unpublished.map(\.itemID))")
    }

    /// Asserts: when the caller's block throws after addPayloads(_:into:), the
    /// transaction rolls back and neither the serving row nor the shadow row
    /// is in the table. The rows were written through the block's handle, so
    /// they share its fate.
    @Test("addPayloads into a caller's transaction rolls back with the block")
    func addPayloadsIntoCallerTransactionRollsBack() async throws {
        struct AbortBlock: Error {}
        let (wrapped, base) = try await seedServingAndShadow()
        let store = VectorStore(storage: wrapped)
        let batch = [input("s1", "model-s"), input("b1", "model-b")]

        await #expect(throws: AbortBlock.self) {
            try await wrapped.transaction { txn in
                try await store.addPayloads(batch, into: txn.rowStore)
                throw AbortBlock()
            }
        }
        #expect(try await generations("s1", in: base.rowStore).isEmpty, "A rolled-back block must leave no model-s row")
        #expect(try await generations("b1", in: base.rowStore).isEmpty, "A rolled-back block must leave no model-b row")
    }
}

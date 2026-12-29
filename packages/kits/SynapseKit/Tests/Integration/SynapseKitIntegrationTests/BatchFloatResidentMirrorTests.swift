// BatchFloatResidentMirrorTests.swift
//
// Batch float writes against the resident float lanes, over real SQLite with the store's write mirror,
// HNSW install guard, shadow swap and load reconciliation working together. Its tests started in the
// unit suite of the same display name, unchanged. Here: the write mirror under an interleaved write.
// Fixtures: BatchFloatResidentMirrorTests+Fixtures.swift. Rust twin pairs by test name:
// rust/src/vector_store/write_mirror_tests.rs.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

@Suite("Write mirror order and change of kind (B-13h, K-352, K-350)", .scratchDirectory)
struct BatchFloatResidentMirrorTests {
    @Test func batchMirrorAppliesCommittedRowUnderInterleavedWrite() async throws {
        let (storage, store, _) = try await seedGraph()
        let fired = SecondWrite()
        let b = vectorB
        await store._armWriteMirrorInterleave(at: .committed) { s in
            await fired.finish()
            try await s.addPayload(
                itemID: Self.key, vectorIndex: 0, payload: VectorPayload(floats: b),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)
        }
        try await store.addPayloads([VectorPayloadInput(
            itemID: Self.key, vectorIndex: 0, payload: VectorPayload(floats: vectorA),
            modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)])
        #expect(await fired.isDone, "the interleaved write must run")
        #expect(await store.hnswIndexResident(for: Self.modelID))
        #expect(await store.floatIndexResident(for: Self.modelID))
        #expect(await store.hnswResidentNodeCounts(for: Self.modelID)?.live == Self.count)
        #expect(await store.floatIndexLiveSlotCount(itemID: Self.key, vectorIndex: 0, modelID: Self.modelID) == 1)
        try await expectServesB(store, metric: .cosine, "batch graph")
        try await expectServesB(store, metric: .l2, "batch exact")
        await storage.close()
    }
}

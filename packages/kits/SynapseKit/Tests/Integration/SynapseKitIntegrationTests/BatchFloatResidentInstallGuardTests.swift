// BatchFloatResidentInstallGuardTests.swift
//
// Batch float writes against the resident float lanes, over real SQLite with the store's write mirror,
// HNSW install guard, shadow swap and load reconciliation working together. Its tests started in the
// unit suite of the same display name, unchanged. Here: the HNSW install guard against a serving
// batch. Fixtures: BatchFloatResidentInstallGuardTests+Fixtures.swift. Rust twin pairs by test name:
// rust/src/vector_store/hnsw_install_guard_tests.rs.

import Foundation
import Testing
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

@Suite("HNSW install guard: no write or delete lost across a rebuild or load (B-13h)", .scratchDirectory)
struct BatchFloatResidentInstallGuardTests {
    @Test func batchServingFloatWriteAbandonsOverlappedRebuild() async throws {
        let (storage, store, _) = try await seed()
        let builds = await store.hnswBuildCount[Self.modelID] ?? 0
        let x = freshVector()
        await store._armHNSWInstallInterleave(at: .rebuild) { s in
            try await s.addPayloads([VectorPayloadInput(
                itemID: "batch-during-rebuild", vectorIndex: 0, payload: VectorPayload(floats: x),
                modelID: Self.modelID, modelVersion: "1", filedAt: Self.filedAt)])
        }
        try await store.rebuildHNSWIndex(for: Self.modelID)
        #expect(await store.hnswBuildCount[Self.modelID] ?? 0 == builds,
                "a rebuild overtaken by a serving batch must abandon its install")
        let hits = try await store.findNearestFloat(probe: x, modelID: Self.modelID, limit: 5)
        #expect(hits.first?.itemID == "batch-during-rebuild")
        await storage.close()
    }
}

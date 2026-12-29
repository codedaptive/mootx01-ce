// ShadowSwapTests+PublishIdempotency.swift: a second publish is a no-op.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    /// Publish idempotency (a separate test from the interrupted flip).
    ///
    /// A second call to `publishShadowGeneration` on a model whose shadow_generation
    /// is already NULL is a no-op: no error thrown, serving generation unchanged.
    ///
    /// This is NOT the crash-mid-publish scenario. It tests the idempotent re-run
    /// that occurs when a process restarts AFTER a successful publish and re-runs
    /// the same publish operation (the code sees shadow_gen=NULL → skips → no-op).
    @Test("publish idempotency — second publish on NULL shadow is a no-op, no corruption")
    func publishIdempotency() async throws {
        let storage = try makeScratchStorage()
        try await storage.open(schema: VectorStore.schemaDeclaration)
        let store = VectorStore(storage: storage)

        var rng = makeRNG(seed: 0x3C33_6666_7777_8888)
        try await populateServing(store: store, modelID: Self.modelID,
                                   count: Self.corpusCount, rng: &rng)

        try await store.beginShadowGeneration(modelIDs: [Self.modelID])
        let now = Date(timeIntervalSince1970: 1_700_000_001)
        for i in 0..<Self.corpusCount {
            let v = randomVector(dim: Self.dim, rng: &rng)
            try await store.addPayload(
                itemID: "new-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1", filedAt: now)
        }

        // First publish: flips serving_gen = 1, clears shadow_gen.
        try await store.publishShadowGeneration(modelIDs: [Self.modelID])

        // Queries must return new-generation results after first publish.
        var rngQuery = makeRNG(seed: 0xAAAA_0001_0002_0003)
        let probe = randomVector(dim: Self.dim, rng: &rngQuery)
        let resultsAfterFirst = try await store.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: 3)
        #expect(resultsAfterFirst.isEmpty == false,
            "queries must return results after first publish")
        for match in resultsAfterFirst {
            #expect(match.itemID.hasPrefix("new-"),
                "post-publish queries must return new-gen items, got '\(match.itemID)'")
        }

        // Second publish (shadow_gen is NULL → no-op): must not throw or corrupt.
        try await store.publishShadowGeneration(modelIDs: [Self.modelID])

        // Queries still return correct results after idempotent re-run.
        let resultsAfterSecond = try await store.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: 3)
        #expect(resultsAfterSecond.isEmpty == false,
            "queries must still return results after idempotent second publish")
        for match in resultsAfterSecond {
            #expect(match.itemID.hasPrefix("new-"),
                "queries after idempotent re-publish must still return new-gen items, got '\(match.itemID)'")
        }
    }
}

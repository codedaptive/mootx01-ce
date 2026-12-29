// ShadowSwapTests+CompletedFlip.swift: reopen after a completed flip.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowSwapTests {
    /// Completed-flip reopen invariant.
    ///
    /// After a successful publish: close and reopen. Assert:
    ///   - registry row has shadow_generation = NULL (flip cleared it)
    ///   - registry row has shadow_state = 'pending-reclaim'
    ///   - serving_generation == the published shadow generation
    ///   - every query returns only new-gen tagged items
    ///
    /// This kills the "shadow not cleared on flip" mutation: if publishShadowGeneration forgot to NULL shadow_generation
    /// the registry would still carry the old shadow pointer, and shadow_state
    /// would not be 'pending-reclaim' — both assertions would fail.
    @Test("completed-flip reopen — registry cleared, shadow_generation NULL, queries return new-gen")
    func completedFlipReopenInvariant() async throws {
        let url = scratchURL("gate3b", "sqlite3")

        var rng = makeRNG(seed: 0x3B33_5555_6666_7777)
        let now = Date(timeIntervalSince1970: 1_700_000_001)

        // ── Instance A: populate, shadow, publish ─────────────────────────
        let storageA = try await openStorage(at: url)
        let storeA = VectorStore(storage: storageA)

        try await populateServing(store: storeA, modelID: Self.modelID,
                                   count: Self.corpusCount, rng: &rng,
                                   prefix: "old")
        let gens = try await storeA.beginShadowGeneration(modelIDs: [Self.modelID])
        let shadowGen = try #require(gens[Self.modelID])
        for i in 0..<Self.corpusCount {
            let v = randomVector(dim: Self.dim, rng: &rng)
            try await storeA.addPayload(
                itemID: "new-\(i)", vectorIndex: 0,
                payload: VectorPayload(floats: v),
                modelID: Self.modelID, modelVersion: "1", filedAt: now)
        }
        try await storeA.publishShadowGeneration(modelIDs: [Self.modelID])
        await storageA.close()

        // ── Instance B: reopen and assert registry + query invariants ─────
        let storageB = try await openStorage(at: url)
        let storeB = VectorStore(storage: storageB)

        // Assert registry state directly on the raw storage.
        let regRows = try await storageB.rowStore.query(
            table: "vector_generations",
            where: .eq(Column(table: "vector_generations", name: "model_id"),
                       .text(Self.modelID)),
            orderBy: [],
            limit: nil,
            offset: nil
        )
        let regRow = try #require(regRows.first,
            "registry row must exist after publish")

        // serving_generation must equal the published shadow generation.
        let servingGen: Int64
        if case let .int(g) = regRow["serving_generation"] ?? .null {
            servingGen = g
        } else {
            servingGen = -1
        }
        #expect(servingGen == shadowGen,
            "serving_generation must equal published shadow gen (\(shadowGen)); got \(servingGen)")

        // shadow_generation must be NULL (cleared by publish transaction).
        let shadowGenNull: Bool
        switch regRow["shadow_generation"] ?? .null {
        case .null: shadowGenNull = true
        default:    shadowGenNull = false
        }
        #expect(shadowGenNull,
            "shadow_generation must be NULL after publish; publish must clear it")

        // shadow_state must be 'pending-reclaim'.
        let shadowState: String?
        if case let .text(s) = regRow["shadow_state"] ?? .null {
            shadowState = s
        } else {
            shadowState = nil
        }
        #expect(shadowState == "pending-reclaim",
            "shadow_state must be 'pending-reclaim' after publish; got \(shadowState ?? "nil")")

        // Queries must return only new-gen items (serving_gen = shadowGen).
        let probe = randomVector(dim: Self.dim, rng: &rng)
        let results = try await storeB.findNearestFloat(
            probe: probe, modelID: Self.modelID, limit: Self.corpusCount)
        #expect(!results.isEmpty,
            "findNearestFloat must return results after close/reopen post-publish")
        for m in results {
            #expect(m.itemID.hasPrefix("new-"),
                "all results must be new-gen items after close/reopen; got '\(m.itemID)'")
            #expect(m.generation == shadowGen,
                "VectorMatch.generation must equal serving generation (\(shadowGen)); got \(m.generation)")
        }

        await storageB.close()
    }
}

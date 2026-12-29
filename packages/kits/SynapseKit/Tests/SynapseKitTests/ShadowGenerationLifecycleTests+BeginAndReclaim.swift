// ShadowGenerationLifecycleTests+BeginAndReclaim.swift: begin over an abandoned shadow, and reclaim of open shadows.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension ShadowGenerationLifecycleTests {
    // MARK: A2 — begin over abandoned shadow deletes stale rows

    /// Asserts: beginShadowGeneration, called on a model that already has a
    /// 'building' shadow, deletes that shadow's rows before allocating the new
    /// generation. No row from the stale generation remains after the second
    /// begin.
    @Test("A2: begin over abandoned shadow removes stale rows")
    func beginOverAbandonedShadowDeletesStaleRows() async throws {
        let storage = try await openVectorStorage()
        let store = VectorStore(storage: storage)
        let modelID = "lifecycle-a2"

        // Write a serving row.
        try await writeBinaryVector(to: store, itemID: "serving-item", modelID: modelID)

        // First begin + write (simulates a crashed reindex).
        let firstShadows = try await store.beginShadowGeneration(modelIDs: [modelID])
        let staleGen = try #require(firstShadows[modelID])
        try await writeBinaryVector(to: store, itemID: "stale-item", modelID: modelID, seed: 0xEE)

        // Pre-condition: stale row exists.
        let staleCountBefore = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: staleGen)
        #expect(staleCountBefore == 1,
                "Pre-condition: stale shadow row must exist before recovery begin")

        // Second begin — the crash-recovery path. Must delete stale rows.
        _ = try await store.beginShadowGeneration(modelIDs: [modelID])

        let staleCountAfter = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: staleGen)
        #expect(staleCountAfter == 0,
                "beginShadowGeneration must delete stale 'building' rows; \(staleCountAfter) remain at gen \(staleGen)")
    }

    // MARK: A3a — reclaim preserves a building shadow from a prior process

    /// Asserts: reclaimSupersededGenerations keeps the rows of a 'building'
    /// shadow begun by a different VectorStore instance (store A seeds the
    /// shadow; reclaim runs on a fresh store B over the same storage). The
    /// registry state, not the opening instance, makes a shadow active.
    /// The explicit abandonShadowGeneration from store B ends it: its rows are
    /// deleted and a later reclaim leaves none at that generation.
    @Test("A3a: reclaim preserves a building shadow from a prior process; abandon ends it")
    func reclaimPreservesBuildingShadowFromPriorProcess() async throws {
        let storage = try await openVectorStorage()
        let modelID = "lifecycle-a3a"

        // Use store A to begin a shadow and write one row into it.
        let storeA = VectorStore(storage: storage)
        try await writeBinaryVector(to: storeA, itemID: "serving-item", modelID: modelID)
        let shadows = try await storeA.beginShadowGeneration(modelIDs: [modelID])
        let shadowGen = try #require(shadows[modelID])
        try await writeBinaryVector(to: storeA, itemID: "shadow-item", modelID: modelID, seed: 0xFF)
        // storeA stops here — the shadow stays 'building' in the registry.

        // Open a FRESH store (simulates process restart).
        let storeB = VectorStore(storage: storage)

        let countBefore = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: shadowGen)
        #expect(countBefore == 1, "Pre-condition: the shadow row must exist before reclaim")

        _ = try await storeB.reclaimSupersededGenerations()

        let countAfterReclaim = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: shadowGen)
        #expect(countAfterReclaim == 1,
                "reclaimSupersededGenerations must keep a building shadow begun by a prior process; \(countAfterReclaim) rows remain")

        _ = try await storeB.abandonShadowGeneration(modelIDs: [modelID])
        _ = try await storeB.reclaimSupersededGenerations()

        let countAfterAbandon = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: shadowGen)
        #expect(countAfterAbandon == 0,
                "After an explicit abandon no row may remain at gen \(shadowGen); \(countAfterAbandon) remain")
        let servingCount = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: 0)
        #expect(servingCount == 1, "The serving row must survive abandon and reclaim; found \(servingCount)")
    }

    // MARK: A3b — reclaim does NOT remove a shadow this instance opened

    /// Asserts: reclaimSupersededGenerations does not touch a 'building' shadow
    /// that this VectorStore instance began.
    @Test("A3b: reclaim preserves a genuinely open shadow")
    func reclaimPreservesOpenShadow() async throws {
        let storage = try await openVectorStorage()
        let store = VectorStore(storage: storage)
        let modelID = "lifecycle-a3b"

        try await writeBinaryVector(to: store, itemID: "serving-item", modelID: modelID)
        let shadows = try await store.beginShadowGeneration(modelIDs: [modelID])
        let shadowGen = try #require(shadows[modelID])
        try await writeBinaryVector(to: store, itemID: "shadow-item", modelID: modelID, seed: 0x11)

        // Reclaim while the shadow is still open in this store.
        _ = try await store.reclaimSupersededGenerations()

        // Shadow row must still exist — it is genuinely in flight.
        let shadowCount = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: shadowGen)
        #expect(shadowCount == 1,
                "reclaimSupersededGenerations must NOT remove an open shadow; found \(shadowCount) rows at gen \(shadowGen)")
    }
}

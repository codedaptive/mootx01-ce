// ShadowGenerationLifecycleTests+Reconcile.swift: reconcile after a swap and during a build.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension ShadowGenerationLifecycleTests {
    // MARK: A4a — reconcileModelVectors rows visible after swap

    /// Asserts: rows written by reconcileModelVectors are visible to a
    /// serving-generation read after a successful publishShadowGeneration.
    @Test("A4a: reconcileModelVectors rows are visible after swap")
    func reconcileRowsVisibleAfterSwap() async throws {
        let storage = try await openVectorStorage()
        let store = VectorStore(storage: storage)
        let modelID = "lifecycle-a4a"

        // Open a shadow and use reconcileModelVectors to write into it.
        _ = try await store.beginShadowGeneration(modelIDs: [modelID])

        let input = VectorPayloadInput(
            itemID: "reconcile-item",
            vectorIndex: 0,
            payload: binaryPayload(seed: 0x22),
            modelID: modelID,
            modelVersion: "v1",
            filedAt: Date(timeIntervalSince1970: 1_700_000_000)
        )
        _ = try await store.reconcileModelVectors(modelID: modelID, expected: [input])

        // Publish the shadow.
        try await store.publishShadowGeneration(modelIDs: [modelID])
        // serving_generation is now 1 (the shadow gen).

        // The reconciled row must exist at generation 1, not at generation 0.
        let servingCount = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: 1)
        #expect(servingCount == 1,
                "reconcileModelVectors row must be at serving generation 1; found \(servingCount)")

        let gen0Count = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: 0)
        #expect(gen0Count == 0,
                "No reconciled row should be at generation 0 after swap; found \(gen0Count)")
    }

    // MARK: A4b — reconcileModelVectors during shadow build preserves serving rows

    /// Asserts: when reconcileModelVectors is called during an open shadow
    /// build, it does not delete serving-generation rows.
    @Test("A4b: reconcileModelVectors during shadow build preserves serving rows")
    func reconcileDuringShadowPreservesServing() async throws {
        let storage = try await openVectorStorage()
        let store = VectorStore(storage: storage)
        let modelID = "lifecycle-a4b"

        // Write a serving-generation row at generation 0.
        try await writeBinaryVector(to: store, itemID: "serving-item", modelID: modelID, seed: 0x33)
        let servingGen: Int64 = 0

        // Pre-condition: "serving-item" exists at gen 0.
        let existsBefore = try await vectorExistsForItem(storage: storage, modelID: modelID,
                                                          itemID: "serving-item", generation: servingGen)
        #expect(existsBefore, "Pre-condition: serving-item must exist at gen \(servingGen)")

        // Open a shadow.
        _ = try await store.beginShadowGeneration(modelIDs: [modelID])

        // Call reconcileModelVectors with an expected set that does NOT include
        // "serving-item". Stale-key detection is scoped to the shadow generation,
        // so the serving-generation row is not a stale candidate.
        let newInput = VectorPayloadInput(
            itemID: "shadow-only-item",
            vectorIndex: 0,
            payload: binaryPayload(seed: 0x44),
            modelID: modelID,
            modelVersion: "v1",
            filedAt: Date(timeIntervalSince1970: 1_700_000_001)
        )
        _ = try await store.reconcileModelVectors(modelID: modelID, expected: [newInput])

        // "serving-item" at gen 0 must still exist — the reconcile was scoped
        // to the shadow generation and must not have touched the serving gen.
        let existsAfter = try await vectorExistsForItem(storage: storage, modelID: modelID,
                                                         itemID: "serving-item", generation: servingGen)
        #expect(existsAfter,
                "reconcileModelVectors must not delete serving-item at serving gen \(servingGen)")
    }
}

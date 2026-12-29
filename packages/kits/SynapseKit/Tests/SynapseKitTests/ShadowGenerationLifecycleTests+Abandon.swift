// ShadowGenerationLifecycleTests+Abandon.swift: abandon deletes the shadow and is idempotent.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

extension ShadowGenerationLifecycleTests {
    // MARK: A1a — abandon deletes shadow rows, serving rows survive

    /// Asserts: abandonShadowGeneration deletes exactly the shadow generation's
    /// rows and leaves every serving-generation row intact and queryable.
    @Test("A1a: abandon deletes shadow rows and preserves serving rows")
    func abandonDeletesShadowPreservesServing() async throws {
        let storage = try await openVectorStorage()
        let store = VectorStore(storage: storage)
        let modelID = "lifecycle-a1a"

        // Write a serving-generation row (generation 0 before any swap).
        try await writeBinaryVector(to: store, itemID: "serving-item", modelID: modelID, seed: 0xAA)
        let servingGen: Int64 = 0

        // Open a shadow and write one row into it.
        let shadows = try await store.beginShadowGeneration(modelIDs: [modelID])
        let shadowGen = try #require(shadows[modelID])
        try await writeBinaryVector(to: store, itemID: "shadow-item", modelID: modelID, seed: 0xBB)

        // Pre-condition: shadow row exists.
        let shadowCountBefore = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: shadowGen)
        #expect(shadowCountBefore == 1, "Pre-condition: shadow row must exist before abandon")

        // Abandon the shadow.
        let deleted = try await store.abandonShadowGeneration(modelIDs: [modelID])

        // Shadow rows must be gone.
        let shadowCountAfter = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: shadowGen)
        #expect(shadowCountAfter == 0,
                "abandon must delete shadow rows; found \(shadowCountAfter) at gen \(shadowGen)")

        // Serving row must still exist.
        let servingCount = try await rawVectorRowCount(storage: storage, modelID: modelID, generation: servingGen)
        #expect(servingCount == 1,
                "abandon must not delete serving rows; found \(servingCount) at gen \(servingGen)")

        // Return map must report the count deleted.
        #expect((deleted[modelID] ?? 0) == 1, "abandon must return count of deleted rows")
    }

    // MARK: A1b — abandon is idempotent

    /// Asserts: calling abandonShadowGeneration twice does not error and the
    /// second call reports zero deleted rows.
    @Test("A1b: abandon is idempotent")
    func abandonIsIdempotent() async throws {
        let storage = try await openVectorStorage()
        let store = VectorStore(storage: storage)
        let modelID = "lifecycle-a1b"

        try await writeBinaryVector(to: store, itemID: "serving-item", modelID: modelID)
        _ = try await store.beginShadowGeneration(modelIDs: [modelID])
        try await writeBinaryVector(to: store, itemID: "shadow-item", modelID: modelID, seed: 0xCC)

        // First abandon: deletes 1 row.
        let first = try await store.abandonShadowGeneration(modelIDs: [modelID])
        #expect((first[modelID] ?? 0) == 1, "First abandon must delete 1 row")

        // Second abandon: no 'building' shadow; must succeed with nothing deleted.
        let second = try await store.abandonShadowGeneration(modelIDs: [modelID])
        #expect((second[modelID] ?? 0) == 0,
                "Second abandon must delete nothing; got \(second[modelID] ?? 0)")
    }

    // MARK: A1c — invariant: no orphan generation after begin → write → abandon

    /// Asserts: after begin → write → abandon, the only generation present in
    /// the vectors table for this model is the serving generation. The abandoned
    /// shadow generation must not appear.
    @Test("A1c: after begin→write→abandon, no orphan generation exists")
    func invariantNoOrphanGenerationAfterAbandon() async throws {
        let storage = try await openVectorStorage()
        let store = VectorStore(storage: storage)
        let modelID = "lifecycle-a1c"

        try await writeBinaryVector(to: store, itemID: "serving-item", modelID: modelID)
        let servingGen: Int64 = 0

        let shadows = try await store.beginShadowGeneration(modelIDs: [modelID])
        let shadowGen = try #require(shadows[modelID])
        try await writeBinaryVector(to: store, itemID: "shadow-item", modelID: modelID, seed: 0xDD)

        try await store.abandonShadowGeneration(modelIDs: [modelID])

        // Query all distinct generations on disk for this model.
        let generations = try await distinctGenerations(storage: storage, modelID: modelID)

        // The abandoned shadow generation must NOT appear.
        #expect(!generations.contains(shadowGen),
                "Abandoned shadow generation \(shadowGen) must not exist on disk after abandon")
        #expect(generations == [servingGen],
                "Only serving generation \(servingGen) should remain; found \(generations)")
    }
}

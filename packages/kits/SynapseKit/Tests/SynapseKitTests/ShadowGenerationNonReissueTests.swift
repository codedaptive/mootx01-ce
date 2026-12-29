// ShadowGenerationNonReissueTests.swift
//
// Proves that an abandoned shadow generation number is never handed out again.
// abandonShadowGeneration keeps the abandoned number in the registry as a
// high-water mark (shadow_generation = N, shadow_state = 'abandoned'), and
// beginShadowGeneration allocates max(serving, shadow_generation) + 1. An
// abandoned mark is inert: publish does not flip it, reclaim leaves it, writes
// land at the serving generation, and buildingShadowGenerations omits it.
//
// Each test names its Rust twin in rust/tests/shadow_generation_nonreissue_tests/ (R-14).
// The helpers are in ShadowGenerationNonReissueTests+Fixtures.swift.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
@testable import SynapseKit

// MARK: - Suite

/// Shadow generation numbers are allocated monotonically per model: abandoning
/// a shadow never frees its number for a later begin, in one session, across a
/// reopen, and across a later publish.
@Suite("ShadowGenerationNonReissue", .serialized, .scratchDirectory)
struct ShadowGenerationNonReissueTests {

    /// Asserts: on a fresh model (serving 0) begin returns 1; after abandoning
    /// it, the next begin returns 2, not the abandoned 1.
    /// Twin: begin_abandon_begin_never_reissues.
    @Test("begin, abandon, begin never reissues the abandoned generation")
    func beginAbandonBeginNeverReissues() async throws {
        let storage = try await openNonReissueStorage()
        let store = VectorStore(storage: storage)
        let model = "nonreissue-t1"

        let first = try await store.beginShadowGeneration(modelIDs: [model])
        #expect(first[model] == 1, "The first shadow of a fresh model must be generation 1; got \(String(describing: first[model]))")
        _ = try await store.abandonShadowGeneration(modelIDs: [model])

        let second = try await store.beginShadowGeneration(modelIDs: [model])
        #expect(second[model] == 2,
                "begin after abandoning shadow 1 must allocate 2, never reissue 1; got \(String(describing: second[model]))")
    }

    /// Asserts: the abandoned number survives a close and reopen of the store
    /// and its SQLite file: begin returns 1, abandon, reopen, begin returns 2.
    /// Twin: begin_abandon_begin_never_reissues_across_reopen.
    @Test("begin, abandon, reopen, begin never reissues the abandoned generation")
    func beginAbandonBeginNeverReissuesAcrossReopen() async throws {
        let url = scratchURL("synapsekit-nonreissue-reopen", "sqlite3")
        let model = "nonreissue-t2"

        do {
            let (storage, store) = try await openNonReissueSession(url: url)
            let first = try await store.beginShadowGeneration(modelIDs: [model])
            #expect(first[model] == 1, "The first shadow of a fresh model must be generation 1; got \(String(describing: first[model]))")
            _ = try await store.abandonShadowGeneration(modelIDs: [model])
            await storage.close()
        }

        let (storage, store) = try await openNonReissueSession(url: url)
        let second = try await store.beginShadowGeneration(modelIDs: [model])
        #expect(second[model] == 2,
                "begin after a reopen must allocate 2, never reissue the abandoned 1; got \(String(describing: second[model]))")
        await storage.close()
    }

    /// Asserts: after begin 1 and abandon, begin returns 2; a write into that
    /// shadow and a publish make 2 the serving generation; the next begin
    /// returns 3.
    /// Twin: abandon_then_publish_then_begin.
    @Test("abandon, begin, publish, begin allocates past both the abandoned and the published generation")
    func abandonThenPublishThenBegin() async throws {
        let storage = try await openNonReissueStorage()
        let store = VectorStore(storage: storage)
        let model = "nonreissue-t3"

        let first = try await store.beginShadowGeneration(modelIDs: [model])
        #expect(first[model] == 1, "The first shadow of a fresh model must be generation 1; got \(String(describing: first[model]))")
        _ = try await store.abandonShadowGeneration(modelIDs: [model])

        let second = try await store.beginShadowGeneration(modelIDs: [model])
        #expect(second[model] == 2,
                "begin after abandoning shadow 1 must allocate 2; got \(String(describing: second[model]))")

        try await writeNonReissueRow(to: store, itemID: "item-0", modelID: model, seed: 0xA5)
        try await store.publishShadowGeneration(modelIDs: [model])
        let serving = try await store.servingGeneration(for: model)
        #expect(serving == 2, "publish must make shadow 2 the serving generation; got \(serving)")

        let third = try await store.beginShadowGeneration(modelIDs: [model])
        #expect(third[model] == 3,
                "begin after publishing 2 must allocate 3; got \(String(describing: third[model]))")
    }

    /// Asserts: after begin 1 and abandon, the registry row is
    /// (serving 0, shadow 1, 'abandoned'). That mark is inert: publish leaves
    /// serving at 0, an unbounded reclaim leaves the row unchanged, a write
    /// lands at serving generation 0, and buildingShadowGenerations omits the
    /// model.
    /// Twin: abandon_keeps_high_water_mark.
    @Test("abandon keeps the abandoned generation as an inert high-water mark")
    func abandonKeepsHighWaterMark() async throws {
        let storage = try await openNonReissueStorage()
        let store = VectorStore(storage: storage)
        let model = "nonreissue-t4"

        let first = try await store.beginShadowGeneration(modelIDs: [model])
        #expect(first[model] == 1, "The first shadow of a fresh model must be generation 1; got \(String(describing: first[model]))")
        _ = try await store.abandonShadowGeneration(modelIDs: [model])

        let afterAbandon = try await registryRow(storage: storage, modelID: model)
        #expect(afterAbandon?.serving == 0 && afterAbandon?.shadow == 1 && afterAbandon?.state == "abandoned",
                "After abandon the registry row must be (0, 1, 'abandoned'); got \(String(describing: afterAbandon))")

        try await store.publishShadowGeneration(modelIDs: [model])
        let serving = try await store.servingGeneration(for: model)
        #expect(serving == 0, "publish over an abandoned mark must be a no-op; serving generation is \(serving)")

        _ = try await store.reclaimSupersededGenerations(batchLimit: nil)
        let afterReclaim = try await registryRow(storage: storage, modelID: model)
        #expect(afterReclaim?.serving == 0 && afterReclaim?.shadow == 1 && afterReclaim?.state == "abandoned",
                "reclaim must leave the abandoned mark (0, 1, 'abandoned'); got \(String(describing: afterReclaim))")

        try await writeNonReissueRow(to: store, itemID: "late-0", modelID: model, seed: 0x5A)
        let raw = try await rawRowGenerations(storage: storage, modelID: model, itemID: "late-0")
        #expect(raw == [0], "A write after abandon must land at serving generation 0; raw generations \(raw)")

        let building = try await store.buildingShadowGenerations()
        #expect(building[model] == nil,
                "buildingShadowGenerations must not list an abandoned shadow; got \(building)")
    }
}

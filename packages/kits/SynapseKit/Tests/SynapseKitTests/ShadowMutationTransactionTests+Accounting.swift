// ShadowMutationTransactionTests+Accounting.swift
//
// Commit effects, part one: routing and accounting. Payloads route to serving or
// to the building shadow as the session left them, and shadow bytes count once,
// on commit, for the build they were written to. Counts for a fresh handle, a
// foreign re-begin and an abandoned build: +RebuildAccounting.
//
// Shared fixtures (the row tap, `TapStorage`, latches and holds, the registry and
// token readers): SynapseKitTestSupport+*.swift. The suite and its traits:
// ShadowMutationTransactionTests.swift.

import Testing
import Foundation
import Synchronization
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowMutationTransactionTests {

    @Test("a payload after an in-session abandon routes to serving and is published at once",
          arguments: ShadowMutationBackend.allCases)
    func payloadAfterInSessionAbandonRoutesToServing(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        try await addOrdinary(store, "served", seed: 36)
        _ = try await store.findNearestFloat(probe: unitVector(36), modelID: Fixture.model, limit: 1)
        try await store.withShadowMutationTransaction { rows in
            _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
            _ = try await store.abandonShadowGeneration(modelIDs: [Fixture.model], into: rows)
            try await store.addPayloads([floatInput("after-abandon", seed: 37)], into: rows)
        }
        #expect(try await generations(tap, item: "after-abandon") == [0])
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == 0)
        try await store.publishResidentIndex()
        let hits = try await store.findNearestFloat(probe: unitVector(37), modelID: Fixture.model, limit: 1)
        #expect(hits.first?.itemID == "after-abandon")
        #expect(hits.first?.generation == 0)
    }

    @Test("a payload after an in-session publish routes to the new serving generation",
          arguments: ShadowMutationBackend.allCases)
    func payloadAfterInSessionPublishRoutesToNewServing(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        try await addOrdinary(store, "served", seed: 38)
        _ = try await store.findNearestFloat(probe: unitVector(38), modelID: Fixture.model, limit: 1)
        try await store.withShadowMutationTransaction { rows in
            _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
            try await store.addPayloads([floatInput("shadow-row", seed: 39)], into: rows)
            try await store.publishShadowRegistry(modelIDs: [Fixture.model], into: rows)
            try await store.addPayloads([floatInput("after-publish", seed: 40)], into: rows)
        }
        #expect(try await generations(tap, item: "shadow-row") == [1])
        #expect(try await generations(tap, item: "after-publish") == [1])
        #expect(try await store.servingGeneration(for: Fixture.model) == 1)
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == Fixture.floatBytes)
        try await store.publishResidentIndex()
        let hits = try await store.findNearestFloat(probe: unitVector(40), modelID: Fixture.model, limit: 5)
        #expect(hits.first?.itemID == "after-publish")
        #expect(hits.allSatisfy { $0.generation == 1 && $0.itemID != "served" },
                "got \(hits.map { ($0.itemID, $0.generation) })")
    }

    @Test("the peak read during a boundary shows committed bytes only, and the session's after commit",
          arguments: ShadowMutationBackend.allCases)
    func peakDuringBoundaryCountsCommittedOnly(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        try await addOrdinary(store, "committed", seed: 41)
        let entered = Latch()
        let release = Latch()
        async let boundary: Void = {
            defer { entered.open() }
            try await store.withShadowMutationTransaction { rows in
                try await store.addPayloads([floatInput("staged", seed: 42)], into: rows)
                entered.open()
                await release.wait()
            }
        }()
        await entered.wait()
        let during = await store.peakShadowStorageBytes(for: Fixture.model)
        release.open()
        try await boundary
        #expect(during == Fixture.floatBytes)
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == 2 * Fixture.floatBytes)
        #expect(await settle(store))
        try await store.publishResidentIndex()
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == 2 * Fixture.floatBytes)
    }

    @Test("receipt of the session's row before the commit effects adds nothing; the effects add it once",
          arguments: ShadowMutationBackend.allCases)
    func receiptBeforeCommitEffectsDoesNotDoubleCount(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        #expect(await settle(store))
        let queuedBefore = await store._residentNotificationWorkForTesting().queued
        let installed = Cell(0)
        await store._setResidentNotificationInstallProbe { changes in
            let count = installed.value
            installed.value = count + changes.count
        }
        let window = Cell<(received: Bool, peak: Int64)?>(nil)
        tap.afterNextWritingCommit {
            let received = await waitUntil {
                await store._residentNotificationWorkForTesting().queued > queuedBefore || installed.value > 0
            }
            window.value = (received, await store.peakShadowStorageBytes(for: Fixture.model))
        }
        try await store.withShadowMutationTransaction { rows in
            try await store.addPayloads([floatInput("session-row", seed: 43)], into: rows)
        }
        let seen = try #require(window.value, "the post-commit hook ran before the boundary returned")
        #expect(seen.received, "the session row's receipt ran inside the window")
        #expect(seen.peak == 0)
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == Fixture.floatBytes)
        #expect(await settle(store))
        try await store.publishResidentIndex()
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == Fixture.floatBytes)
    }
}

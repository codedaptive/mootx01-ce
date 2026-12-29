// ShadowMutationTransactionTests+ParticipantSafety.swift
//
// Participants (S-288), continued: begin into allocates beyond an abandoned
// number and leaves no cached shadow when it rolls back; an owned clear deletes
// only its expected building generation; no participant deletes serving rows;
// a failed commit leaves everything unchanged.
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
    @Test("begin into allocates beyond an abandoned shadow number",
          arguments: ShadowMutationBackend.allCases)
    func beginIntoAllocatesBeyondAbandonedShadow(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        _ = try await store.abandonShadowGeneration(modelIDs: [Fixture.model])
        let begun = try await store.withShadowMutationTransaction { rows in
            try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
        }
        #expect(begun == [Fixture.model: 2])
        #expect(try await store.buildingShadowGenerations() == [Fixture.model: 2])
    }

    @Test("a begin into that rolls back leaves no cached shadow",
          arguments: ShadowMutationBackend.allCases)
    func rolledBackBeginIntoLeavesNoCachedShadow(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        try await addOrdinary(store, "served", seed: 22)
        await #expect(throws: BodyAbort()) {
            try await store.withShadowMutationTransaction { rows in
                _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
                throw BodyAbort()
            }
        }
        #expect(try await store.buildingShadowGenerations().isEmpty)
        try await addOrdinary(store, "after", seed: 23)
        #expect(try await generations(tap, item: "after") == [0], "an ordinary write still routes to serving")
        try await store.publishShadowGeneration(modelIDs: [Fixture.model])
        #expect(try await store.servingGeneration(for: Fixture.model) == 0, "no phantom shadow is published")
        #expect(try await registry(tap) == nil)
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == 0)
    }

    @Test("an owned clear deletes only the expected building generation of its model",
          arguments: ShadowMutationBackend.allCases)
    func ownedClearTouchesOnlyExpectedBuilding(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        try await addOrdinary(store, "served-a", seed: 24)
        try await addOrdinary(store, "served-b", seed: 25)
        try await addOrdinary(store, "other-served", Fixture.other, seed: 26)
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model, Fixture.other])
        try await addOrdinary(store, "shadow-a", seed: 27)
        try await addOrdinary(store, "shadow-b", seed: 28)
        try await addOrdinary(store, "other-shadow", Fixture.other, seed: 29)
        let cleared = try await store.withShadowMutationTransaction { rows in
            try await store.clearOwnedShadowGeneration(modelID: Fixture.model, expectedGeneration: 1, into: rows)
        }
        #expect(cleared == 2)
        #expect(try await vectorCount(tap, generation: 1) == 0)
        #expect(try await vectorCount(tap, generation: 0) == 2)
        #expect(try await vectorCount(tap, Fixture.other, generation: 1) == 1)
        #expect(try await vectorCount(tap, Fixture.other, generation: 0) == 1)
        #expect(try await registry(tap) == RegistryRow(serving: 0, shadow: 1, state: "building"))
        #expect(try await registry(tap, Fixture.other) == RegistryRow(serving: 0, shadow: 1, state: "building"))
    }

    @Test("on a registry whose building shadow equals serving, no participant deletes serving rows",
          arguments: ShadowMutationBackend.allCases)
    func participantsNeverDeleteServingGeneration(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let setup = VectorStore(storage: tap)
        try await addOrdinary(setup, "served-a", seed: 30)
        try await addOrdinary(setup, "served-b", seed: 31)
        try await tap.backing.rowStore.upsert(
            table: "vector_generations",
            values: ["model_id": .text(Fixture.model), "serving_generation": .int(0),
                     "shadow_generation": .int(0), "shadow_state": .text("building")],
            conflictColumns: ["model_id"])
        let store = VectorStore(storage: tap)
        let clear = await caught {
            try await store.withShadowMutationTransaction { rows in
                try await store.clearOwnedShadowGeneration(modelID: Fixture.model, expectedGeneration: 0, into: rows)
            }
        }
        #expect(isInvalidPayload(clear), "got \(String(describing: clear))")
        #expect(try await vectorCount(tap, generation: 0) == 2)
        let abandoned = try await store.withShadowMutationTransaction { rows in
            try await store.abandonShadowGeneration(modelIDs: [Fixture.model], into: rows)
        }
        #expect(abandoned.isEmpty)
        #expect(try await vectorCount(tap, generation: 0) == 2)
        #expect(try await registry(tap) == RegistryRow(serving: 0, shadow: 0, state: "building"))
        let begun = try await store.withShadowMutationTransaction { rows in
            try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
        }
        #expect(begun == [Fixture.model: 1])
        #expect(try await vectorCount(tap, generation: 0) == 2)
    }

    @Test("a commit that fails leaves durable rows, caches, accounting and claims unchanged",
          arguments: ShadowMutationBackend.allCases)
    func failedCommitLeavesEverythingUnchanged(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let claims = VectorRepresentationClaims(storage: tap)
        try await addOrdinary(store, "served", seed: 32)
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        try await addOrdinary(store, "shadow-row", seed: 33)
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == Fixture.floatBytes)
        tap.failNextWritingCommit()
        let bodyRan = Cell(false)
        await #expect(throws: SynapseKitError.storeUnavailable(String(describing: InjectedCommitFailure()))) {
            try await store.withShadowMutationTransaction { rows in
                try await store.addPayloads([floatInput("session-row", seed: 34)], into: rows)
                try await claims.registerClaim(consumer: "corpus", key: Fixture.key, now: Fixture.now, into: rows)
                _ = try await store.beginShadowGeneration(modelIDs: [Fixture.other], into: rows)
                try await store.publishShadowRegistry(modelIDs: [Fixture.model], into: rows)
                bodyRan.value = true
            }
        }
        #expect(bodyRan.value)
        #expect(try await registry(tap) == RegistryRow(serving: 0, shadow: 1, state: "building"))
        #expect(try await registry(tap, Fixture.other) == nil)
        #expect(try await generations(tap, item: "session-row").isEmpty)
        #expect(try await vectorCount(tap, generation: 1) == 1)
        #expect(try await store.servingGeneration(for: Fixture.model) == 0)
        #expect(try await store.buildingShadowGenerations() == [Fixture.model: 1])
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == Fixture.floatBytes)
        #expect(try await claims.claimants(key: Fixture.key).isEmpty)
        try await addOrdinary(store, "after", seed: 35)
        #expect(try await generations(tap, item: "after") == [1])
        try await store.withShadowMutationTransaction { _ in }
    }
}

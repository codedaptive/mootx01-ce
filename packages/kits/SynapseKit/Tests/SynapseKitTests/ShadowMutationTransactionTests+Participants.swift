// ShadowMutationTransactionTests+Participants.swift
//
// Participants (S-288): each participant's transition commits and rolls back
// with the caller's token advance, and a stale token stops it before any write;
// publish into skips an abandoned shadow, and an owned clear of an abandoned
// number refuses after a re-begin, its caught refusal leaving the boundary
// committable. Begin, owned-clear and failed-commit bounds: +ParticipantSafety.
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

    @Test("each participant's transition commits with the caller's token advance, and rolls back with it",
          arguments: ShadowMutationParticipant.allCases, ShadowMutationBackend.allCases)
    func tokenAtomicityPerParticipant(_ participant: ShadowMutationParticipant,
                                      _ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let claims = VectorRepresentationClaims(storage: tap)
        try await participant.arrange(store, claims)
        await #expect(throws: InjectedBeforeAdvance()) {
            try await store.withShadowMutationTransaction { rows in
                #expect(try await readToken(rows) == 0)
                try await participant.perform(store, claims, rows)
                throw InjectedBeforeAdvance()
            }
        }
        #expect(try await storedToken(tap) == 0)
        #expect(!(try await participant.transitioned(tap, claims)), "rolled back with the token")
        try await store.withShadowMutationTransaction { rows in
            let token = try #require(try await readToken(rows))
            try await participant.perform(store, claims, rows)
            try await writeToken(rows, token + 1)
        }
        #expect(try await storedToken(tap) == 1)
        #expect(try await participant.transitioned(tap, claims), "committed with the token")
    }

    @Test("a stale token stops the body before any write, whatever the participant",
          arguments: ShadowMutationParticipant.allCases, ShadowMutationBackend.allCases)
    func staleGuardWritesNothingPerParticipant(_ participant: ShadowMutationParticipant,
                                               _ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let claims = VectorRepresentationClaims(storage: tap)
        try await participant.arrange(store, claims)
        let writesBefore = tap.tap.writes()
        await #expect(throws: StaleToken(expected: 7, found: 0)) {
            try await store.withShadowMutationTransaction { rows in
                let found = try await readToken(rows) ?? -1
                guard found == 7 else { throw StaleToken(expected: 7, found: found) }
                try await participant.perform(store, claims, rows)
                try await writeToken(rows, 8)
            }
        }
        #expect(tap.tap.writes() == writesBefore)
        #expect(try await storedToken(tap) == 0)
        #expect(!(try await participant.transitioned(tap, claims)))
    }

    @Test("publishShadowRegistry into skips an abandoned shadow and a model with none",
          arguments: ShadowMutationBackend.allCases)
    func publishRegistryIntoSkipsAbandonedShadow(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        try await addOrdinary(store, "served", seed: 18)
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        try await addOrdinary(store, "shadow-row", seed: 19)
        _ = try await store.abandonShadowGeneration(modelIDs: [Fixture.model])
        #expect(try await registry(tap) == RegistryRow(serving: 0, shadow: 1, state: "abandoned"))
        #expect(await settle(store))
        try await store.withShadowMutationTransaction { rows in
            try await store.publishShadowRegistry(modelIDs: [Fixture.model, Fixture.other], into: rows)
        }
        #expect(try await registry(tap) == RegistryRow(serving: 0, shadow: 1, state: "abandoned"))
        #expect(try await registry(tap, Fixture.other) == nil)
        #expect(try await store.servingGeneration(for: Fixture.model) == 0)
        #expect(try await generations(tap, item: "served") == [0])
    }

    @Test("an owned clear of an abandoned number refuses after a re-begin and keeps the new shadow",
          arguments: ShadowMutationBackend.allCases)
    func clearOwnedRefusesAfterAbandonAndRebegin(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        #expect(try await store.beginShadowGeneration(modelIDs: [Fixture.model]) == [Fixture.model: 1])
        try await addOrdinary(store, "first-build", seed: 20)
        _ = try await store.abandonShadowGeneration(modelIDs: [Fixture.model])
        #expect(try await store.beginShadowGeneration(modelIDs: [Fixture.model]) == [Fixture.model: 2])
        try await addOrdinary(store, "second-build", seed: 21)
        let error = await caught {
            try await store.withShadowMutationTransaction { rows in
                try await store.clearOwnedShadowGeneration(modelID: Fixture.model, expectedGeneration: 1, into: rows)
            }
        }
        #expect(isInvalidPayload(error), "got \(String(describing: error))")
        #expect(try await generations(tap, item: "second-build") == [2])
        #expect(try await registry(tap) == RegistryRow(serving: 0, shadow: 2, state: "building"))
    }

    @Test("a caught stale owned-clear refusal leaves the boundary committable",
          arguments: ShadowMutationBackend.allCases)
    func caughtOwnedClearRefusalLeavesBoundaryCommittable(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        #expect(try await store.beginShadowGeneration(modelIDs: [Fixture.model]) == [Fixture.model: 1])
        try await store.withShadowMutationTransaction { rows in
            try await writeToken(rows, 1)
            let error = await caught {
                try await store.clearOwnedShadowGeneration(modelID: Fixture.model, expectedGeneration: 2, into: rows)
            }
            guard case let .invalidPayload(detail)? = error as? SynapseKitError else {
                Issue.record("expected invalidPayload, got \(String(describing: error))")
                return
            }
            #expect(detail == "expected generation is not the owned building shadow")
        }
        #expect(try await storedToken(tap) == 1)
        #expect(try await registry(tap) == RegistryRow(serving: 0, shadow: 1, state: "building"))
    }
}

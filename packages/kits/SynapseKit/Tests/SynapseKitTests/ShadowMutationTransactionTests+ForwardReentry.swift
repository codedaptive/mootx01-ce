// ShadowMutationTransactionTests+ForwardReentry.swift
//
// Admission and refusals: re-entry from the caller's own forward, and the session's
// context. Re-entry from a forward and an overlapping operation are refused with
// no I/O; tasks that inherit the body's context are accepted; a refusal the body
// swallows still rolls the boundary back.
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
    @Test("a participant re-entering from the caller's own forward is refused with no I/O",
          arguments: ShadowMutationBackend.allCases)
    func reentrantParticipantFromDirectForwardIsRefused(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let session = Cell<(any RowStore)?>(nil)
        let inner = Cell<InnerCall?>(nil)
        tap.tap.on(.write, "caller_tokens") {
            guard let rows = session.value else { return }
            inner.value = await innerCall(tap.tap) {
                try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
            }
        }
        await #expect(throws: SynapseKitError.invalidPayload(Fixture.refused)) {
            try await store.withShadowMutationTransaction { rows in
                session.value = rows
                try await writeToken(rows, 1)
            }
        }
        let call = try #require(inner.value, "the hook ran inside the caller's token write")
        #expect(isInvalidPayload(call.error), "got \(String(describing: call.error))")
        #expect(call.io == 0)
        #expect(try await storedToken(tap) == 0)
        #expect(try await registry(tap) == nil)
    }

    @Test("a forward re-entering from the caller's own forward is refused with no I/O",
          arguments: ShadowMutationBackend.allCases)
    func reentrantForwardFromDirectForwardIsRefused(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let session = Cell<(any RowStore)?>(nil)
        let inner = Cell<InnerCall?>(nil)
        tap.tap.on(.write, "caller_tokens") {
            guard let rows = session.value else { return }
            inner.value = await innerCall(tap.tap) { try await rows.query(table: "caller_tokens") }
        }
        await #expect(throws: SynapseKitError.invalidPayload(Fixture.refused)) {
            try await store.withShadowMutationTransaction { rows in
                session.value = rows
                try await writeToken(rows, 1)
            }
        }
        let call = try #require(inner.value, "the hook ran inside the caller's token write")
        #expect(isTransactionConflict(call.error), "got \(String(describing: call.error))")
        #expect(call.io == 0)
        #expect(try await storedToken(tap) == 0)
    }

    @Test("a session operation overlapping another one is refused with no I/O",
          arguments: ShadowMutationBackend.allCases)
    func overlappingSessionOperationIsRefused(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let hold = Hold()
        tap.tap.on(.write, "vector_generations") { await hold.arrive() }
        let seen = Cell<(payload: InnerCall, forward: InnerCall)?>(nil)
        await #expect(throws: SynapseKitError.invalidPayload(Fixture.refused)) {
            try await store.withShadowMutationTransaction { rows in
                async let first = { () async throws -> [String: Int64] in
                    defer { hold.reached.open() }
                    return try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
                }()
                await hold.reached.wait()
                let payload = await innerCall(tap.tap) {
                    try await store.addPayloads([floatInput("overlap", seed: 3)], into: rows)
                }
                let forward = await innerCall(tap.tap) { try await rows.query(table: "caller_tokens") }
                seen.value = (payload, forward)
                hold.release()
                _ = try await first
            }
        }
        #expect(hold.fired, "the first participant was held inside its registry write")
        let outcome = try #require(seen.value)
        #expect(isInvalidPayload(outcome.payload.error), "got \(String(describing: outcome.payload.error))")
        #expect(outcome.payload.io == 0)
        #expect(isTransactionConflict(outcome.forward.error), "got \(String(describing: outcome.forward.error))")
        #expect(outcome.forward.io == 0)
        #expect(try await registry(tap) == nil)
        #expect(try await vectorCount(tap) == 0)
    }

    @Test("Swift accepts participants and forwards from tasks that inherit the body's context",
          arguments: ShadowMutationBackend.allCases)
    func inheritedContextFollowsTransactionOwnership(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let begun = try await store.withShadowMutationTransaction { rows in
            async let child = store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
            let generations = try await child
            try await withThrowingTaskGroup(of: Void.self) { group in
                group.addTask { try await store.addPayloads([floatInput("group-child", seed: 4)], into: rows) }
                try await group.waitForAll()
            }
            try await Task { try await writeToken(rows, 1) }.value
            try await store.addPayloads([floatInput("body", seed: 5)], into: rows)
            return generations
        }
        #expect(begun == [Fixture.model: 1])
        #expect(try await registry(tap) == RegistryRow(serving: 0, shadow: 1, state: "building"))
        #expect(try await generations(tap, item: "group-child") == [1])
        #expect(try await generations(tap, item: "body") == [1])
        #expect(try await storedToken(tap) == 1)
    }

    @Test("a refusal the body swallows still rolls the boundary back",
          arguments: ShadowMutationBackend.allCases)
    func refusedOperationRollsBackTheBoundary(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let swallowed = Cell<(any Error)?>(nil)
        await #expect(throws: SynapseKitError.invalidPayload(Fixture.refused)) {
            try await store.withShadowMutationTransaction { rows in
                _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
                try await store.addPayloads([floatInput("in-shadow", seed: 6)], into: rows)
                try await writeToken(rows, 1)
                swallowed.value = await caught { try await rows.delete(table: "vectors", where: .isTrue) }
            }
        }
        #expect(isTransactionConflict(swallowed.value), "got \(String(describing: swallowed.value))")
        #expect(try await registry(tap) == nil)
        #expect(try await vectorCount(tap) == 0)
        #expect(try await storedToken(tap) == 0)
        #expect(try await store.buildingShadowGenerations().isEmpty)
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == 0)
    }
}

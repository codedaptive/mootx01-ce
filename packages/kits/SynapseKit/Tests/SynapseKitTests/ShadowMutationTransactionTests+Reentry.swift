// ShadowMutationTransactionTests+Reentry.swift
//
// Admission and refusals: re-entry. A payload or a begin re-entering from inside
// begin's registry calls, a participant or forward from a detached task, and
// rows that escape the body are refused with no I/O. Re-entry from the caller's
// own forward and the session's context: +ForwardReentry.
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

    @Test("a payload re-entering from begin's registry upsert is refused with no I/O",
          arguments: ShadowMutationBackend.allCases)
    func reentrantPayloadInBeginUpsertWindowIsRefused(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let session = Cell<(any RowStore)?>(nil)
        let inner = Cell<InnerCall?>(nil)
        tap.tap.on(.write, "vector_generations", after: true) {
            guard let rows = session.value else { return }
            inner.value = await innerCall(tap.tap) {
                try await store.addPayloads([floatInput("reentrant", seed: 1)], into: rows)
            }
        }
        await #expect(throws: SynapseKitError.invalidPayload(Fixture.refused)) {
            try await store.withShadowMutationTransaction { rows in
                session.value = rows
                _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
            }
        }
        let call = try #require(inner.value, "the hook ran inside begin's registry upsert")
        #expect(isInvalidPayload(call.error), "got \(String(describing: call.error))")
        #expect(call.io == 0)
        #expect(try await registry(tap) == nil)
        #expect(try await vectorCount(tap) == 0)
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == 0)
    }

    @Test("a begin re-entering from begin's registry query is refused with no I/O",
          arguments: ShadowMutationBackend.allCases)
    func reentrantBeginInRegistryQueryIsRefused(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let session = Cell<(any RowStore)?>(nil)
        let inner = Cell<InnerCall?>(nil)
        tap.tap.on(.read, "vector_generations", after: true) {
            guard let rows = session.value else { return }
            inner.value = await innerCall(tap.tap) {
                try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
            }
        }
        await #expect(throws: SynapseKitError.invalidPayload(Fixture.refused)) {
            try await store.withShadowMutationTransaction { rows in
                session.value = rows
                _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
            }
        }
        let call = try #require(inner.value, "the hook ran inside begin's registry read")
        #expect(isInvalidPayload(call.error), "got \(String(describing: call.error))")
        #expect(call.io == 0)
        #expect(try await registry(tap) == nil)
        #expect(try await store.buildingShadowGenerations().isEmpty)
    }

    @Test("a participant or forward from a detached task is refused before I/O",
          arguments: ShadowMutationBackend.allCases)
    func participantFromForeignContextIsRefused(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let seen = Cell<(participant: (any Error)?, forward: (any Error)?, io: Int)?>(nil)
        await #expect(throws: SynapseKitError.invalidPayload(Fixture.refused)) {
            try await store.withShadowMutationTransaction { rows in
                seen.value = await Task.detached {
                    let before = tap.tap.count
                    let participant = await caught {
                        try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
                    }
                    let forward = await caught { try await rows.query(table: "caller_tokens") }
                    return (participant, forward, tap.tap.count - before)
                }.value
            }
        }
        let outcome = try #require(seen.value)
        #expect(isInvalidPayload(outcome.participant), "got \(String(describing: outcome.participant))")
        #expect(isTransactionConflict(outcome.forward), "got \(String(describing: outcome.forward))")
        #expect(outcome.io == 0)
        #expect(try await registry(tap) == nil)
    }

    @Test("rows that escape the body are refused after it returns",
          arguments: ShadowMutationBackend.allCases)
    func escapedRowsAfterBodyAreRefused(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let escaped = Cell<(any RowStore)?>(nil)
        try await store.withShadowMutationTransaction { rows in
            escaped.value = rows
            _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
        }
        let rows = try #require(escaped.value)
        let before = tap.tap.count
        let read = await caught { try await rows.query(table: "vectors") }
        let write = await caught { try await writeToken(rows, 9) }
        let begin = await caught { try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows) }
        let payload = await caught { try await store.addPayloads([floatInput("late", seed: 2)], into: rows) }
        #expect(isTransactionEnded(read), "got \(String(describing: read))")
        #expect(isTransactionEnded(write), "got \(String(describing: write))")
        #expect(isInvalidPayload(begin), "got \(String(describing: begin))")
        #expect(isInvalidPayload(payload), "got \(String(describing: payload))")
        #expect(tap.tap.count == before)
        #expect(try await registry(tap) == RegistryRow(serving: 0, shadow: 1, state: "building"))
        #expect(try await vectorCount(tap) == 0)
        #expect(try await storedToken(tap) == 0)
    }
}

// ShadowMutationTransactionTests+Close.swift
//
// Close and errors: an operation still running when the body returns rolls the
// boundary back, one that ends first lets it commit, and an error the body
// throws comes out unchanged.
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

    // MARK: Close

    @Test("an operation still running when the body returns rolls the boundary back",
          arguments: ShadowMutationBackend.allCases)
    func operationOutstandingAtCloseRollsBack(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let hold = Hold()
        let closed = Latch()
        tap.tap.on(.write, "vector_generations") { await hold.arrive() }
        await store._setSessionCloseProbeForTesting { closed.open() }
        let child = Cell<Task<Void, any Error>?>(nil)
        async let boundary: Void = {
            defer { closed.open() }
            try await store.withShadowMutationTransaction { rows in
                child.value = Task {
                    defer { hold.reached.open() }
                    _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
                }
                await hold.reached.wait()
            }
        }()
        await closed.wait()
        hold.release()
        var outcome: (any Error)?
        do { try await boundary } catch { outcome = error }
        _ = await child.value?.result
        #expect(hold.fired)
        #expect(outcome as? SynapseKitError == .invalidPayload(Fixture.outstanding), "got \(String(describing: outcome))")
        #expect(try await registry(tap) == nil)
        #expect(try await store.buildingShadowGenerations().isEmpty)
    }

    @Test("an operation that ends before the body returns lets the boundary commit",
          arguments: ShadowMutationBackend.allCases)
    func operationExitBeforeCloseCommits(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let hold = Hold()
        tap.tap.on(.write, "vector_generations") { await hold.arrive() }
        try await store.withShadowMutationTransaction { rows in
            let task = Task {
                defer { hold.reached.open() }
                _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
            }
            await hold.reached.wait()
            hold.release()
            try await task.value
        }
        #expect(hold.fired)
        #expect(try await registry(tap) == RegistryRow(serving: 0, shadow: 1, state: "building"))
    }

    @Test("an operation released inside the close section, after the snapshot, still rolls back",
          arguments: ShadowMutationBackend.allCases)
    func operationExitAfterCloseSnapshotRollsBack(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let hold = Hold()
        tap.tap.on(.write, "vector_generations") { await hold.arrive() }
        await store._setSessionCloseProbeForTesting { hold.release() }
        let child = Cell<Task<Void, any Error>?>(nil)
        var outcome: (any Error)?
        do {
            try await store.withShadowMutationTransaction { rows in
                child.value = Task {
                    defer { hold.reached.open() }
                    _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
                }
                await hold.reached.wait()
            }
        } catch {
            outcome = error
        }
        hold.release()
        _ = await child.value?.result
        #expect(hold.fired)
        #expect(outcome as? SynapseKitError == .invalidPayload(Fixture.outstanding), "got \(String(describing: outcome))")
        #expect(try await registry(tap) == nil)
    }

    // MARK: Errors

    @Test("a StorageError thrown by the body comes out unchanged and rolls back",
          arguments: ShadowMutationBackend.allCases)
    func bodyStorageErrorPropagatesUnchanged(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        await #expect(throws: StorageError.constraintViolation(detail: "token moved")) {
            try await store.withShadowMutationTransaction { rows in
                _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
                try await writeToken(rows, 1)
                throw StorageError.constraintViolation(detail: "token moved")
            }
        }
        #expect(try await registry(tap) == nil)
        #expect(try await storedToken(tap) == 0)
    }

    @Test("a caller-defined error thrown by the body comes out unchanged and rolls back",
          arguments: ShadowMutationBackend.allCases)
    func bodyTypedErrorPropagatesUnchanged(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        await #expect(throws: StaleToken(expected: 3, found: 0)) {
            try await store.withShadowMutationTransaction { rows in
                try await store.addPayloads([floatInput("staged", seed: 17)], into: rows)
                throw StaleToken(expected: 3, found: 0)
            }
        }
        #expect(try await vectorCount(tap) == 0)
    }
}

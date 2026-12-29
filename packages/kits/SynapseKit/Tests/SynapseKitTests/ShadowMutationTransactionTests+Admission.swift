// ShadowMutationTransactionTests+Admission.swift
//
// Admission and refusals: the boundary against ordinary work. Ordinary
// operations, claims and a second boundary are busy while a boundary is open,
// the boundary is busy while an ordinary operation is in flight, and an
// ordinary call or a nested boundary inside the body is refused. Fencing and
// eviction: +Fencing.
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

    @Test("ordinary operations, claims and a second boundary are busy while a boundary is open",
          arguments: ShadowMutationBackend.allCases)
    func ordinaryOperationBusyDuringBoundary(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let claims = VectorRepresentationClaims(storage: tap)
        try await addOrdinary(store, "seed-row", seed: 8)
        let entered = Latch()
        let release = Latch()
        let nestedInvoked = Cell(false)
        async let boundary: Void = {
            defer { entered.open() }
            try await store.withShadowMutationTransaction { _ in
                entered.open()
                await release.wait()
            }
        }()
        await entered.wait()
        var ordinary: [(String, (any Error)?)] = []
        ordinary.append(("servingGeneration", await caught { try await store.servingGeneration(for: Fixture.model) }))
        ordinary.append(("addPayload", await caught { try await addOrdinary(store, "busy", seed: 9) }))
        ordinary.append(("findNearestFloat", await caught {
            try await store.findNearestFloat(probe: unitVector(8), modelID: Fixture.model, limit: 1)
        }))
        ordinary.append(("buildingShadowGenerations", await caught { try await store.buildingShadowGenerations() }))
        ordinary.append(("beginShadowGeneration", await caught {
            try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        }))
        ordinary.append(("publishResidentIndex", await caught { try await store.publishResidentIndex() }))
        ordinary.append(("registerClaim", await caught {
            try await claims.registerClaim(consumer: "corpus", key: Fixture.key, now: Fixture.now)
        }))
        ordinary.append(("claimants", await caught { try await claims.claimants(key: Fixture.key) }))
        let second = await caught { try await store.withShadowMutationTransaction { _ in nestedInvoked.value = true } }
        release.open()
        try await boundary
        for (name, error) in ordinary {
            #expect(error as? SynapseKitError == .storeUnavailable(Fixture.busy), "\(name): got \(String(describing: error))")
        }
        #expect(isStoreUnavailable(second), "got \(String(describing: second))")
        #expect(!nestedInvoked.value)
        #expect(try await generations(tap, item: "busy").isEmpty)
        #expect(try await store.servingGeneration(for: Fixture.model) == 0)
    }

    @Test("the boundary is busy while an ordinary operation is in flight, and admitted after it",
          arguments: ShadowMutationBackend.allCases)
    func boundaryBusyWhileOrdinaryInFlight(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let hold = Hold()
        tap.tap.on(.write, "vectors") { await hold.arrive() }
        async let write: Void = {
            defer { hold.reached.open() }
            try await addOrdinary(store, "in-flight", seed: 10)
        }()
        await hold.reached.wait()
        let invoked = Cell(false)
        let busy = await caught { try await store.withShadowMutationTransaction { _ in invoked.value = true } }
        hold.release()
        try await write
        #expect(hold.fired, "the ordinary write was held inside its row write")
        #expect(isStoreUnavailable(busy), "got \(String(describing: busy))")
        #expect(!invoked.value)
        try await store.withShadowMutationTransaction { rows in
            try await store.addPayloads([floatInput("after", seed: 11)], into: rows)
        }
        #expect(try await vectorCount(tap) == 2)
    }

    @Test("an ordinary call or a nested boundary inside the body is refused",
          arguments: ShadowMutationBackend.allCases)
    func nestedOrdinaryCallInBodyIsRefused(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let otherTap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let otherStore = VectorStore(storage: otherTap)
        let claims = VectorRepresentationClaims(storage: tap)
        let seen = Cell<[(String, (any Error)?)]>([])
        let nestedInvoked = Cell(false)
        await #expect(throws: BodyAbort()) {
            try await store.withShadowMutationTransaction { _ in
                var calls: [(String, (any Error)?)] = []
                calls.append(("servingGeneration", await caught { try await store.servingGeneration(for: Fixture.model) }))
                calls.append(("findNearestFloat", await caught {
                    try await store.findNearestFloat(probe: unitVector(12), modelID: Fixture.model, limit: 1)
                }))
                calls.append(("claimants", await caught { try await claims.claimants(key: Fixture.key) }))
                calls.append(("nested same store", await caught {
                    try await store.withShadowMutationTransaction { _ in nestedInvoked.value = true }
                }))
                calls.append(("nested other store", await caught {
                    try await otherStore.withShadowMutationTransaction { _ in nestedInvoked.value = true }
                }))
                seen.value = calls
                throw BodyAbort()
            }
        }
        let calls = seen.value
        try #require(calls.count == 5)
        for (name, error) in calls.prefix(3) {
            #expect(error as? SynapseKitError == .storeUnavailable(Fixture.busy), "\(name): got \(String(describing: error))")
        }
        for (name, error) in calls.suffix(2) {
            #expect(isStoreUnavailable(error), "\(name): got \(String(describing: error))")
        }
        #expect(!nestedInvoked.value)
    }
}

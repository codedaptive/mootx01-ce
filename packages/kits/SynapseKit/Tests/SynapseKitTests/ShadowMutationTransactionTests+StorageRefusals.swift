// ShadowMutationTransactionTests+StorageRefusals.swift
//
// Admission and refusals: `.asOf` reads on session rows are gated, and claims
// into foreign or value-type storage and a VectorStore over a value-type Storage
// are refused, each with no I/O.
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
    @Test("asOf reads on session rows: .asOf is gated without I/O, nil and .present go through the session",
          arguments: ShadowMutationBackend.allCases)
    func asOfReadOnSessionRows(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        let escaped = Cell<(any RowStore)?>(nil)
        let inside = Cell<(gated: InnerCall, presentRows: Int, presentIO: Int)?>(nil)
        try await store.withShadowMutationTransaction { rows in
            escaped.value = rows
            let gated = await innerCall(tap.tap) {
                try await rows.query(table: "vectors", where: nil, orderBy: [], limit: nil, offset: nil,
                                     asOf: .asOf(.init(packed: 500)))
            }
            let before = tap.tap.count
            let present = try await rows.query(table: "caller_tokens", where: nil, orderBy: [], limit: nil,
                                               offset: nil, asOf: .present)
            inside.value = (gated, present.count, tap.tap.count - before)
        }
        let seen = try #require(inside.value)
        #expect(seen.gated.error as? StorageError == .featureGated(feature: "asOfQuery"))
        #expect(seen.gated.io == 0)
        #expect(seen.presentRows == 1)
        #expect(seen.presentIO > 0)

        let rows = try #require(escaped.value)
        let afterPresent = await innerCall(tap.tap) {
            try await rows.query(table: "caller_tokens", where: nil, orderBy: [], limit: nil, offset: nil,
                                 asOf: .present)
        }
        let afterNil = await innerCall(tap.tap) {
            try await rows.query(table: "caller_tokens", where: nil, orderBy: [], limit: nil, offset: nil, asOf: nil)
        }
        let afterGated = await innerCall(tap.tap) {
            try await rows.query(table: "caller_tokens", where: nil, orderBy: [], limit: nil, offset: nil,
                                 asOf: .asOf(.init(packed: 500)))
        }
        #expect(isTransactionEnded(afterPresent.error), "got \(String(describing: afterPresent.error))")
        #expect(isTransactionEnded(afterNil.error), "got \(String(describing: afterNil.error))")
        #expect(afterGated.error as? StorageError == .featureGated(feature: "asOfQuery"))
        #expect(afterPresent.io + afterNil.io + afterGated.io == 0)
    }

    @Test("claims into session rows refuse a claims object on another or a value-type storage",
          arguments: ShadowMutationBackend.allCases)
    func claimsIntoRefusesForeignStorage(_ backend: ShadowMutationBackend) async throws {
        let tapA = try await openTap(backend)
        let tapB = try await openTap(backend)
        let store = VectorStore(storage: tapA)
        let own = VectorRepresentationClaims(storage: tapA)
        let foreign = VectorRepresentationClaims(storage: tapB)
        let valueTyped = VectorRepresentationClaims(storage: ValueStorage(backing: tapB))

        try await store.withShadowMutationTransaction { rows in
            try await own.registerClaim(consumer: "corpus", key: Fixture.key, now: Fixture.now, into: rows)
        }
        #expect(try await own.claimants(key: Fixture.key) == ["corpus"])

        let calls = Cell<[(String, (any Error)?, Int)]>([])
        await #expect(throws: SynapseKitError.invalidPayload(Fixture.refused)) {
            try await store.withShadowMutationTransaction { rows in
                var seen: [(String, (any Error)?, Int)] = []
                for (name, claims) in [("foreign", foreign), ("valueTyped", valueTyped)] {
                    let before = tapA.tap.count + tapB.tap.count
                    let register = await caught {
                        try await claims.registerClaim(consumer: "glk", key: Fixture.key, now: Fixture.now, into: rows)
                    }
                    let release = await caught { try await claims.releaseClaim(consumer: "corpus", key: Fixture.key, into: rows) }
                    let io = tapA.tap.count + tapB.tap.count - before
                    seen.append(("\(name) register", register, io))
                    seen.append(("\(name) release", release, io))
                }
                calls.value = seen
            }
        }
        #expect(calls.value.count == 4)
        for (name, error, io) in calls.value {
            #expect(isInvalidPayload(error), "\(name): got \(String(describing: error))")
            #expect(io == 0, "\(name)")
        }
        #expect(try await own.claimants(key: Fixture.key) == ["corpus"])
        #expect(try await foreign.claimants(key: Fixture.key).isEmpty)
    }

    @Test("a VectorStore over a value-type Storage refuses the boundary and keeps its ordinary calls",
          arguments: ShadowMutationBackend.allCases)
    func valueTypeStorageBoundaryIsRefused(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: ValueStorage(backing: tap))
        let invoked = Cell(false)
        await #expect(throws: SynapseKitError.storeUnavailable(Fixture.valueType)) {
            try await store.withShadowMutationTransaction { _ in invoked.value = true }
        }
        #expect(!invoked.value)
        #expect(tap.tap.writes() == 0)
        try await addOrdinary(store, "ordinary", seed: 7)
        #expect(try await store.servingGeneration(for: Fixture.model) == 0)
        let hits = try await store.findNearestFloat(probe: unitVector(7), modelID: Fixture.model, limit: 1)
        #expect(hits.first?.itemID == "ordinary")
    }
}

// ShadowMutationTransactionTests+Fencing.swift
//
// Admission and refusals: extension readers are fenced during a boundary, and
// memory-pressure eviction during one runs at once.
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
    @Test("extension readers are fenced during a boundary, and no stale no-shadow read survives its commit",
          arguments: ShadowMutationBackend.allCases)
    func negativeCacheAndExtensionReadersAreFenced(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        try await addOrdinary(store, "served", seed: 13)
        #expect(try await store.servingGeneration(for: Fixture.model) == 0)
        #expect(try await store.buildingShadowGenerations().isEmpty)
        let entered = Latch()
        let release = Latch()
        async let boundary: [String: Int64] = {
            defer { entered.open() }
            return try await store.withShadowMutationTransaction { rows in
                let begun = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
                entered.open()
                await release.wait()
                return begun
            }
        }()
        await entered.wait()
        var readers: [(String, (any Error)?)] = []
        readers.append(("spanVectors", await caught {
            try await store.spanVectors(itemIDs: ["served"], modelID: Fixture.model)
        }))
        readers.append(("nearestSpans", await caught {
            try await store.nearestSpans(queryVector: unitVector(13), modelID: Fixture.model,
                                         admitted: ["served"], limit: 1)
        }))
        readers.append(("nearestContainers", await caught {
            try await store.nearestContainers(queryVector: unitVector(13), spanModelID: Fixture.model,
                                              spanGeneration: 0, admittedRevisions: ["node": "r1"], limit: 1)
        }))
        readers.append(("centroidContributions", await caught { try await store.centroidContributions(itemIDs: ["served"]) }))
        release.open()
        #expect(try await boundary == [Fixture.model: 1])
        for (name, error) in readers {
            #expect(error as? SynapseKitError == .storeUnavailable(Fixture.busy), "\(name): got \(String(describing: error))")
        }
        try await addOrdinary(store, "after-commit", seed: 14)
        #expect(try await generations(tap, item: "after-commit") == [1], "an ordinary write after commit routes to the new shadow")
        #expect(try await store.buildingShadowGenerations() == [Fixture.model: 1])
    }

    @Test("memory-pressure eviction during a boundary runs at once and the commit still publishes",
          arguments: ShadowMutationBackend.allCases)
    func evictionDuringBoundary(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        try await addOrdinary(store, "old", seed: 15)
        #expect(try await store.findNearestFloat(probe: unitVector(15), modelID: Fixture.model, limit: 1).first?.itemID == "old")
        let entered = Latch()
        let release = Latch()
        async let boundary: Void = {
            defer { entered.open() }
            try await store.withShadowMutationTransaction { rows in
                try await store.addPayloads([floatInput("new", seed: 16)], into: rows)
                entered.open()
                await release.wait()
            }
        }()
        await entered.wait()
        await store.evictFloatIndices()
        release.open()
        try await boundary
        try await store.publishResidentIndex()
        #expect(try await store.findNearestFloat(probe: unitVector(16), modelID: Fixture.model, limit: 1).first?.itemID == "new")
        #expect(try await store.findNearestFloat(probe: unitVector(15), modelID: Fixture.model, limit: 1).first?.itemID == "old")
    }
}

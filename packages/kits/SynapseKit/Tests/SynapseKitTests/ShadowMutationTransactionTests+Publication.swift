// ShadowMutationTransactionTests+Publication.swift
//
// Commit effects, part two: publication. Committed serving payloads and registry
// flips are served after `publishResidentIndex`, a boundary publish then
// rebuild persists a graph, and a failed resident publish retries without
// replaying the transition.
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

    @Test("a commit of serving payloads only is served right after publishResidentIndex",
          arguments: ShadowMutationBackend.allCases)
    func servingPayloadOnlyCommitIsPublishedImmediately(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        try await addOrdinary(store, "old", seed: 53)
        try await store.addPayloads([binaryInput("old-bin", Fixture.other, seed: 54)])
        _ = try await store.findNearestFloat(probe: unitVector(53), modelID: Fixture.model, limit: 1)
        _ = try await store.findNearest(probe: engramFor(54), modelID: Fixture.other, limit: 1)
        try await store.withShadowMutationTransaction { rows in
            try await store.addPayloads([floatInput("new", seed: 55), binaryInput("new-bin", Fixture.other, seed: 56)],
                                        into: rows)
        }
        try await store.publishResidentIndex()
        let floatHits = try await store.findNearestFloat(probe: unitVector(55), modelID: Fixture.model, limit: 1)
        let binaryHits = try await store.findNearest(probe: engramFor(56), modelID: Fixture.other, limit: 1)
        #expect(floatHits.first?.itemID == "new")
        #expect(binaryHits.first?.itemID == "new-bin")
    }

    @Test("registry-only commits complete, and are served right after publishResidentIndex",
          arguments: ShadowMutationBackend.allCases)
    func registryOnlyCommitCompletesAndPublishesImmediately(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        for i in 0..<4 { try await addOrdinary(store, "old-\(i)", seed: 60 + UInt64(i)) }
        _ = try await store.findNearestFloat(probe: unitVector(60), modelID: Fixture.model, limit: 4)
        let begun = try await store.withShadowMutationTransaction { rows in
            try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
        }
        #expect(begun == [Fixture.model: 1])
        try await store.publishResidentIndex()
        #expect(try await store.buildingShadowGenerations() == [Fixture.model: 1])
        for i in 0..<4 { try await addOrdinary(store, "new-\(i)", seed: 70 + UInt64(i)) }
        #expect(try await generations(tap, item: "new-0") == [1])
        try await store.withShadowMutationTransaction { rows in
            try await store.publishShadowRegistry(modelIDs: [Fixture.model], into: rows)
        }
        try await store.publishResidentIndex()
        #expect(try await store.servingGeneration(for: Fixture.model) == 1)
        let hits = try await store.findNearestFloat(probe: unitVector(70), modelID: Fixture.model, limit: 4)
        #expect(hits.count == 4)
        #expect(hits.allSatisfy { $0.itemID.hasPrefix("new-") && $0.generation == 1 },
                "got \(hits.map { ($0.itemID, $0.generation) })")
    }

    @Test("boundary publish, then publishResidentIndex and rebuildHNSWIndex, persists and serves a graph at G",
          arguments: ShadowMutationBackend.allCases)
    func boundaryPublishThenResidentPublishAndRebuildPersistsGraph(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap, hnswThreshold: 10)
        for i in 0..<20 { try await addOrdinary(store, "old-\(i)", seed: 100 + UInt64(i)) }
        try await store.rebuildHNSWIndex(for: Fixture.model)
        #expect(try await graphRows(tap, generation: 0) > 0, "setup: a graph at the old generation")
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        for i in 0..<20 { try await addOrdinary(store, "new-\(i)", seed: 200 + UInt64(i)) }
        try await store.withShadowMutationTransaction { rows in
            try await store.publishShadowRegistry(modelIDs: [Fixture.model], into: rows)
        }
        #expect(try await graphRows(tap, generation: 0) == 0, "the participant deletes retired graph rows")
        try await store.publishResidentIndex()
        try await store.rebuildHNSWIndex(for: Fixture.model)
        #expect(try await graphRows(tap, generation: 1) > 0)
        let hits = try await store.findNearestFloat(probe: unitVector(200), modelID: Fixture.model, limit: 5)
        #expect(hits.first?.itemID == "new-0")
        #expect(hits.allSatisfy { $0.generation == 1 })
        #expect(await store.lastServedGraphGeneration(for: Fixture.model) == 1)
    }

    @Test("after a boundary publish and before any rebuild, float queries are exact over generation G",
          arguments: ShadowMutationBackend.allCases)
    func boundaryPublishBeforeRebuildServesExact(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap, hnswThreshold: 10)
        for i in 0..<20 { try await addOrdinary(store, "old-\(i)", seed: 300 + UInt64(i)) }
        try await store.rebuildHNSWIndex(for: Fixture.model)
        _ = try await store.findNearestFloat(probe: unitVector(300), modelID: Fixture.model, limit: 5)
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        var corpus: [(id: String, v: [Float])] = []
        for i in 0..<20 {
            let seed = 400 + UInt64(i)
            corpus.append((id: "new-\(i)", v: unitVector(seed)))
            try await addOrdinary(store, "new-\(i)", seed: seed)
        }
        try await store.withShadowMutationTransaction { rows in
            try await store.publishShadowRegistry(modelIDs: [Fixture.model], into: rows)
        }
        try await store.publishResidentIndex()
        let probe = unitVector(999)
        let hits = try await store.findNearestFloat(probe: probe, modelID: Fixture.model, limit: 5)
        let expected = cosineTop(corpus, probe, 5)
        #expect(hits.first?.itemID == expected.first)
        #expect(Set(hits.map(\.itemID)) == Set(expected))
        #expect(hits.allSatisfy { $0.generation == 1 })
        #expect(await store.lastServedGraphGeneration(for: Fixture.model) != 1, "no graph at G answered")
        #expect(try await graphRows(tap) == 0)
    }

    @Test("a failing publishResidentIndex after a boundary publish retries without replaying the transition",
          arguments: ShadowMutationBackend.allCases)
    func residentPublishFailureRetriesWithoutReplay(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        for i in 0..<4 { try await addOrdinary(store, "old-\(i)", seed: 500 + UInt64(i)) }
        _ = try await store.findNearestFloat(probe: unitVector(500), modelID: Fixture.model, limit: 4)
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        for i in 0..<4 { try await addOrdinary(store, "new-\(i)", seed: 600 + UInt64(i)) }
        try await store.withShadowMutationTransaction { rows in
            try await store.publishShadowRegistry(modelIDs: [Fixture.model], into: rows)
            try await writeToken(rows, 1)
        }
        let committed = try await registry(tap)
        #expect(committed == RegistryRow(serving: 1, shadow: nil, state: "pending-reclaim"))
        let registryWrites = tap.tap.writes(to: "vector_generations")
        tap.tap.failNext(.read, "vectors", with: .backendError(underlying: "injected recovery fault"))
        let first = await caught { try await store.publishResidentIndex() }
        #expect(first != nil, "the first post-commit publish fails")
        #expect(try await registry(tap) == committed)
        #expect(try await storedToken(tap) == 1)
        try await store.publishResidentIndex()
        #expect(tap.tap.writes(to: "vector_generations") == registryWrites, "no durable transition is replayed")
        let hits = try await store.findNearestFloat(probe: unitVector(600), modelID: Fixture.model, limit: 4)
        #expect(hits.first?.itemID == "new-0")
        #expect(hits.allSatisfy { $0.itemID.hasPrefix("new-") && $0.generation == 1 })
    }
}

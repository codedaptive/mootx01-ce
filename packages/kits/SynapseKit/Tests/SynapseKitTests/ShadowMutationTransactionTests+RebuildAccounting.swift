// ShadowMutationTransactionTests+RebuildAccounting.swift
//
// Commit effects, part one, continued: shadow bytes count from zero for a
// building shadow inherited by a fresh handle or re-begun by another storage
// object, and a late receipt for an abandoned build credits no later build.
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
    @Test("a session payload into a building shadow inherited by a fresh handle counts from zero",
          arguments: ShadowMutationBackend.allCases)
    func reopenedBuildingShadowSessionPayloadCountsFromZero(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let first = VectorStore(storage: tap)
        _ = try await first.beginShadowGeneration(modelIDs: [Fixture.model])
        try await addOrdinary(first, "first-handle", seed: 44)
        let store = VectorStore(storage: tap)
        await #expect(throws: BodyAbort()) {
            try await store.withShadowMutationTransaction { rows in
                try await store.addPayloads([floatInput("rolled-a", seed: 45), floatInput("rolled-b", seed: 46)],
                                            into: rows)
                throw BodyAbort()
            }
        }
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == 0)
        try await store.withShadowMutationTransaction { rows in
            try await store.addPayloads([floatInput("committed", seed: 47)], into: rows)
        }
        #expect(try await generations(tap, item: "committed") == [1])
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == Fixture.floatBytes)
    }

    @Test("a session payload after another storage object re-began the shadow counts fresh (SQLite only)")
    func sessionPayloadAfterForeignRebeginCountsFresh() async throws {
        let url = scratchURL("foreign-rebegin", "sqlite3")
        let tap = try await prepare(TapStorage(backing: try sqliteStorage(at: url)))
        let store = VectorStore(storage: tap)
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        try await addOrdinary(store, "first-build", seed: 48)
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == Fixture.floatBytes)

        let foreignStorage = try sqliteStorage(at: url)
        try await foreignStorage.open(schema: VectorStore.schemaDeclaration)
        let foreign = VectorStore(storage: foreignStorage)
        _ = try await foreign.abandonShadowGeneration(modelIDs: [Fixture.model])
        #expect(try await foreign.beginShadowGeneration(modelIDs: [Fixture.model]) == [Fixture.model: 2])

        try await store.withShadowMutationTransaction { rows in
            try await store.addPayloads([floatInput("fresh-a", seed: 49), floatInput("fresh-b", seed: 50)], into: rows)
        }
        #expect(try await generations(tap, item: "fresh-a") == [2])
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == 2 * Fixture.floatBytes)
        await foreignStorage.close()
    }

    @Test("a late receipt for an abandoned build does not credit the build that follows it",
          arguments: ShadowMutationBackend.allCases)
    func abandonedEpochLateCreditDoesNotInflateRebuild(_ backend: ShadowMutationBackend) async throws {
        // Choose the held observer before the first caller-row write subscribes.
        // Keeping its receipt out of the store also keeps the commit worker from
        // racing the boundary's non-waiting admission.
        let receiptHold = Hold()
        defer { receiptHold.release() }
        let tap = try await prepare(TapStorage(backing: try plainStorage(backend), receiptHold: receiptHold))
        let store = VectorStore(storage: tap)
        let receivedItems = Cell<[String]>([])
        let stagedReceived = Latch()
        await store._setCommittedChangeTapForTesting { change in
            guard case let .text(item)? = change.values?["item_id"] else { return }
            receivedItems.value = receivedItems.value + [item]
            if item == "staged-old-build" { stagedReceived.open() }
        }
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        try await tap.transaction { txn in
            try await store.addPayloads([floatInput("staged-old-build", seed: 51)], into: txn.rowStore)
        }
        await receiptHold.reached.wait()
        let begun = try await store.withShadowMutationTransaction { rows in
            _ = try await store.abandonShadowGeneration(modelIDs: [Fixture.model], into: rows)
            let generations = try await store.beginShadowGeneration(modelIDs: [Fixture.model], into: rows)
            try await store.addPayloads([floatInput("new-build", seed: 52)], into: rows)
            return generations
        }
        #expect(begun == [Fixture.model: 2])
        #expect(!receivedItems.value.contains("staged-old-build"), "the abandoned build's receipt stayed held through the boundary")
        receiptHold.release()
        // Observe receipt at the store, not just at the gate, before settling:
        // the peak assertion must include the abandoned build's late delivery.
        await stagedReceived.wait()
        #expect(await settle(store))
        try await store.publishResidentIndex()
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == Fixture.floatBytes)
        #expect(try await generations(tap, item: "staged-old-build").isEmpty)
    }
}

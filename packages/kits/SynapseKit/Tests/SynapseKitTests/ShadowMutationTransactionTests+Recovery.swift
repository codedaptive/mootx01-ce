// ShadowMutationTransactionTests+Recovery.swift
//
// Recovery: late delivery around a boundary. A late redelivery repeats no
// effect, and a recovery that read before the boundary cannot install over its
// commit. The commit-worker cases (a change the worker could not install during
// a boundary is installed after it; an idle worker never refuses a boundary) are
// in the integration group:
// Tests/Integration/SynapseKitIntegrationTests/ShadowMutationTransactionIntegrationTests.swift.
//
// Shared fixtures (the row tap, `TapStorage`, latches and holds, the registry and
// token readers): SynapseKitTestSupport+*.swift. The suite and its traits:
// ShadowMutationTransactionTests.swift.

import Testing
import Foundation
import EngramLib
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport
@testable import SynapseKit

extension ShadowMutationTransactionTests {

    @Test("late redelivery of a session payload does not repeat its effects",
          arguments: ShadowMutationBackend.allCases)
    func lateNotificationAfterBoundaryIsIdempotent(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let ledger = ResidentMemoryLedger(budget: .unbounded, physicalMemoryBytes: 0)
        let store = VectorStore(storage: tap, residentMemoryLedger: ledger)
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        let captured = Cell<TableChange?>(nil)
        let received = Latch()
        await store._setCommittedChangeTapForTesting { change in
            if change.values?["item_id"] == .text("shadow-row") {
                captured.value = change
                received.open()
            }
        }
        try await store.withShadowMutationTransaction { rows in
            try await store.addPayloads([floatInput("shadow-row", seed: 800), floatInput("served", Fixture.other, seed: 801)],
                                        into: rows)
        }
        await received.wait()
        #expect(await settle(store))
        try await store.publishResidentIndex()
        let beforeHits = try await store.findNearestFloat(probe: unitVector(801), modelID: Fixture.other, limit: 5)
        let beforeBytes = ledger.reservedBytes
        let beforePeak = await store.peakShadowStorageBytes(for: Fixture.model)
        let beforeCount = await store.liveFloatCount(for: Fixture.other)
        #expect(beforeHits.map(\.itemID) == ["served"])
        #expect(beforeBytes > 0)
        #expect(beforePeak == Fixture.floatBytes)
        let change = try #require(captured.value)
        await store._redeliverCommittedChangeForTesting(change)
        await store._redeliverCommittedChangeForTesting(change)
        #expect(await settle(store))
        let afterHits = try await store.findNearestFloat(probe: unitVector(801), modelID: Fixture.other, limit: 5)
        #expect(afterHits.map(\.itemID) == beforeHits.map(\.itemID))
        #expect(afterHits.map(\.generation) == beforeHits.map(\.generation))
        #expect(ledger.reservedBytes == beforeBytes)
        #expect(await store.liveFloatCount(for: Fixture.other) == beforeCount)
        #expect(await store.peakShadowStorageBytes(for: Fixture.model) == beforePeak)
        #expect(try await vectorCount(tap, Fixture.other) == 1)
        #expect(try await vectorCount(tap, generation: 1) == 1)
    }

    @Test("a recovery that read before a boundary cannot install over its commit",
          arguments: ShadowMutationBackend.allCases)
    func staleRevisionInstallAfterBoundaryIsDiscarded(_ backend: ShadowMutationBackend) async throws {
        let tap = try await openTap(backend)
        let store = VectorStore(storage: tap)
        for i in 0..<4 { try await addOrdinary(store, "old-\(i)", seed: 900 + UInt64(i)) }
        _ = try await store.findNearestFloat(probe: unitVector(900), modelID: Fixture.model, limit: 4)
        _ = try await store.beginShadowGeneration(modelIDs: [Fixture.model])
        for i in 0..<4 { try await addOrdinary(store, "new-\(i)", seed: 950 + UInt64(i)) }
        try #require(await settle(store))
        let entry = Hold()
        // A failed step must not leave a worker parked; release is idempotent.
        defer { entry.release() }
        // Keep the worker from recovering first and leaving the publish nothing to read.
        await store._setCommitWorkerEntryHoldForTesting { await entry.arrive() }
        try await tap.transaction { txn in
            try await store.addPayloads([floatInput("owed", Fixture.other, seed: 990)], into: txn.rowStore)
        }
        try #require(await waitUntil { entry.fired }, "the owed receipt's worker parked before admission")
        let hold = Hold()
        tap.tap.on(.read, "vectors") { await hold.arrive() }
        async let recovery: Void = {
            defer { hold.reached.open() }
            try await store.publishResidentIndex()
        }()
        await hold.reached.wait()
        let invoked = Cell(false)
        let busy = await caught { try await store.withShadowMutationTransaction { _ in invoked.value = true } }
        hold.release()
        try await recovery
        #expect(hold.fired, "the recovery was held inside its snapshot read")
        #expect(isStoreUnavailable(busy), "got \(String(describing: busy))")
        #expect(!invoked.value)
        // The parked worker takes an ordinary permit while reinstalling. Settle
        // after releasing it so that work finishes before the next boundary.
        entry.release()
        await store._setCommitWorkerEntryHoldForTesting(nil)
        #expect(await settle(store))
        try await store.withShadowMutationTransaction { rows in
            try await store.publishShadowRegistry(modelIDs: [Fixture.model], into: rows)
        }
        #expect(await settle(store))
        try await store.publishResidentIndex()
        let hits = try await store.findNearestFloat(probe: unitVector(950), modelID: Fixture.model, limit: 4)
        #expect(hits.count == 4)
        #expect(hits.allSatisfy { $0.itemID.hasPrefix("new-") && $0.generation == 1 },
                "got \(hits.map { ($0.itemID, $0.generation) })")
    }
}

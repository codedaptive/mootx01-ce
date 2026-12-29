// ResidentAdmissionCapTests+SharedLedgerRelease.swift
//
// ResidentAdmissionCapTests: behaviours (e) to (g), one ledger shared by two stores, and (i), a
// reserved build that caches nothing releases. The suite: ResidentAdmissionCapTests.swift; its
// helpers: ResidentAdmissionCapTests+Fixtures.swift.

import Testing
import EngramLib
import PersistenceKit
import PersistenceKitSQLite
import Foundation
@testable import SynapseKit

extension ResidentAdmissionCapTests {
    @Test("two stores on one ledger: the second index is refused and the scan answers")
    func secondStoreRefusedWhenSharedCapFitsOneIndex() async throws {
        let ledger = makeLedger(.bytes(Self.oneIndexBytes))
        let first = try await makeStore(ledger: ledger)
        let second = try await makeStore(ledger: ledger)
        try await insertLedgerCorpus(into: first)
        try await insertLedgerCorpus(into: second)

        _ = try await first.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
        #expect(await first.floatIndexResident(for: modelID) == true)
        #expect(ledger.reservedBytes == Self.oneIndexBytes)

        let matches = try await second.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
        #expect(await second.floatIndexResident(for: modelID) == false)
        #expect(await second.floatIndexAdmissionRefusalCount == 1)
        #expect(ledger.refusalCount == 1)
        #expect(ledger.reservedBytes == Self.oneIndexBytes)
        // The scan path ranks the exact-direction match first.
        #expect(matches.count == 3)
        #expect(matches.first?.itemID == "p")
        #expect(matches.first?.distance == 0)
    }

    @Test("dropping the first store's index releases its charge and the second admits")
    func secondStoreAdmitsAfterFirstIndexDropped() async throws {
        let ledger = makeLedger(.bytes(Self.oneIndexBytes))
        let first = try await makeStore(ledger: ledger)
        let second = try await makeStore(ledger: ledger)
        try await insertLedgerCorpus(into: first)
        try await insertLedgerCorpus(into: second)

        _ = try await first.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
        _ = try await second.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
        #expect(await second.floatIndexResident(for: modelID) == false)

        await first.evictFloatIndices()
        #expect(ledger.reservedBytes == 0)

        _ = try await second.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
        #expect(await second.floatIndexResident(for: modelID) == true)
        #expect(ledger.reservedBytes == Self.oneIndexBytes)
    }

    @Test("a released store leaves nothing charged on its ledger")
    func deinitReleasesCharges() async throws {
        let ledger = makeLedger(.bytes(Self.oneIndexBytes))
        var store: VectorStore? = try await makeStore(ledger: ledger)
        try await insertLedgerCorpus(into: store!)
        _ = try await store!.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
        #expect(await store!.floatIndexResident(for: modelID) == true)
        #expect(ledger.reservedBytes == Self.oneIndexBytes)

        store = nil
        #expect(ledger.reservedBytes == 0)

        // The freed cap admits a new store's index.
        let next = try await makeStore(ledger: ledger)
        try await insertLedgerCorpus(into: next)
        _ = try await next.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
        #expect(await next.floatIndexResident(for: modelID) == true)
    }

    // MARK: - Behaviour (i): a reserved build that caches nothing releases

    @Test("a build whose full fetch throws releases its charge")
    func buildWhoseFetchThrowsReleasesCharge() async throws {
        let ledger = makeLedger(.bytes(Self.oneIndexBytes))
        let (store, storage) = try await makeFaultStore(ledger: ledger)
        try await insertLedgerCorpus(into: store)

        // Count and sample succeed, so the build reserves; the full fetch throws.
        storage.faultNextFullFetch(.throwing)
        await #expect(throws: (any Error).self) {
            _ = try await store.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
        }
        #expect(await store.floatIndexResident(for: modelID) == false)
        #expect(ledger.reservedBytes == 0)

        // The released cap admits the next build in full.
        _ = try await store.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
        #expect(await store.floatIndexResident(for: modelID) == true)
        #expect(ledger.reservedBytes == Self.oneIndexBytes)
    }

    @Test("a build whose full fetch finds no rows releases its charge")
    func buildWhoseFetchFindsNoRowsReleasesCharge() async throws {
        let ledger = makeLedger(.bytes(Self.oneIndexBytes))
        let (store, storage) = try await makeFaultStore(ledger: ledger)
        try await insertLedgerCorpus(into: store)

        // The rows vanish between the count and the full fetch: no index is
        // cached and the table scan answers.
        storage.faultNextFullFetch(.empty)
        let matches = try await store.findNearestFloat(probe: [1, 0], modelID: modelID, limit: 3)
        #expect(matches.first?.itemID == "p")
        #expect(await store.floatIndexResident(for: modelID) == false)
        #expect(ledger.reservedBytes == 0)
    }
}

// RecallTombstoneFilterTests: shared rows tests. The suite and its traits are declared in RecallTombstoneFilterTests.swift.
// Past 150 lines: the tombstone shared-rows cases (the retained bit, the reconcile sweep, destroy, the candidate filter, the clock gate), six tests.

import CorpusKitTestSupport
import Testing
import Foundation
import PersistenceKit
import SynapseKit
import CorpusKitProviders
import CorpusKit

extension RecallTombstoneFilterTests {
    /// T7, row assertions. While the foreign claim is held, a reconcile must leave the
    /// tombstone's shared rows in place (ruling point 1). Once every foreign claim is
    /// released, the next reconcile must delete them (ruling point 3).
    @Test("reconcile deletes a tombstone's shared rows only after the last claim is released")
    func reconcileSweepsSharedRowsAfterLastClaimRelease() async throws {
        let fixture = try await Self.makeFixture(Self.abcDocs)
        try await Self.registerForeignClaims(fixture)
        try await fixture.engine.removeContent(id: Self.idA, now: Self.now)

        try await fixture.engine.reconcileConfiguredProviders(now: Self.now)
        let whileClaimed = try await Self.riRows(Self.idA, fixture)
        for lane in Self.claimedLanes {
            #expect(whileClaimed.contains { $0.vectorIndex == lane },
                    "reconcile deleted tombstoned \(Self.idA)'s lane-\(lane) row while another consumer still claims it")
        }
        let whileClaimedState = try await Self.indexState(Self.idA, fixture)
        #expect(whileClaimedState?.isSharedRowsRetained == true,
                "tombstoned \(Self.idA) lost its shared-rows-retained bit while its family is still claimed")

        let claims = VectorRepresentationClaims(storage: fixture.storage)
        for lane in Self.claimedLanes {
            try await claims.releaseClaim(
                consumer: Self.foreignConsumer, key: Self.riKey(fixture, lane: lane))
        }
        try await fixture.engine.reconcileConfiguredProviders(now: Self.now)

        let afterRelease = try await Self.rowsOf(Self.idA, fixture.storage)
        #expect(afterRelease.isEmpty,
                "tombstoned \(Self.idA) keeps \(afterRelease.count) vector row(s) after the last claim was released: \(afterRelease)")
        let releasedState = try await Self.indexState(Self.idA, fixture)
        #expect(releasedState?.isRemoved == true,
                "\(Self.idA) is no longer tombstoned after the release sweep")
        #expect(releasedState?.isSharedRowsRetained == false,
                "tombstoned \(Self.idA) still sets shared-rows-retained after its last claim was released")

        let survivorRows = try await Self.riRows(Self.idB, fixture)
        for lane in Self.claimedLanes {
            #expect(survivorRows.contains { $0.vectorIndex == lane },
                    "reconcile deleted surviving \(Self.idB)'s lane-\(lane) row")
        }
    }

    /// T6. A removal while another consumer claims the tombstone's family sets the
    /// shared-rows-retained bit, next to the removed bit.
    @Test("removal with a foreign claim sets the shared-rows-retained bit with the removed bit")
    func removalWithForeignClaimSetsSharedRowsBit() async throws {
        let fixture = try await Self.makeFixture(Self.abcDocs)
        try await Self.registerForeignClaims(fixture)
        try await fixture.engine.removeContent(id: Self.idA, now: Self.now)

        let stateA = try await Self.indexState(Self.idA, fixture)
        let state = try #require(stateA, "precondition: removeContent leaves a \(Self.idA) state row")
        #expect(state.isRemoved, "\(Self.idA) is not tombstoned after removeContent")
        #expect(state.isSharedRowsRetained,
                "tombstoned \(Self.idA) does not record that its shared rows were retained")
    }

    /// T6, the negative case. With no foreign claim every family is exclusively the
    /// engine's, so the removal deletes all rows and the bit stays clear.
    @Test("removal without a foreign claim leaves the shared-rows-retained bit clear")
    func removalWithoutForeignClaimClearsSharedRowsBit() async throws {
        let fixture = try await Self.makeFixture(Self.abcDocs)
        try await fixture.engine.removeContent(id: Self.idA, now: Self.now)

        let stateA = try await Self.indexState(Self.idA, fixture)
        let state = try #require(stateA, "precondition: removeContent leaves a \(Self.idA) state row")
        #expect(state.isRemoved, "\(Self.idA) is not tombstoned after removeContent")
        #expect(!state.isSharedRowsRetained,
                "tombstoned \(Self.idA) records retained shared rows although no other consumer claims its family")
    }

    /// T8. Destroying the recall index keeps the tombstones whose shared rows it left in
    /// place, because the filter still needs them. Every live state row goes.
    @Test("destroy recall index keeps retained tombstones and drops live state rows")
    func destroyRecallIndexKeepsRetainedTombstones() async throws {
        let fixture = try await Self.makeFixture(Self.abcDocs)
        try await Self.registerForeignClaims(fixture)
        try await fixture.engine.removeContent(id: Self.idA, now: Self.now)

        try await fixture.engine.destroyRecallIndex()

        let stateA = try await Self.indexState(Self.idA, fixture)
        let tombstone = try #require(stateA,
                                     "destroyRecallIndex dropped the retained tombstone of \(Self.idA)")
        #expect(tombstone.isRemoved, "\(Self.idA) lost its removed bit through destroyRecallIndex")
        #expect(tombstone.isSharedRowsRetained,
                "\(Self.idA) lost its shared-rows-retained bit through destroyRecallIndex")

        for survivorID in [Self.idB, Self.idC] {
            let stateSurvivor = try await Self.indexState(survivorID, fixture)
            #expect(stateSurvivor == nil,
                    "destroyRecallIndex kept the live state row of \(survivorID)")
        }
    }

    /// T9. The store answers which candidate IDs are tombstoned in one read. A candidate
    /// with no state row is not removed, and an empty candidate set yields an empty set.
    @Test("removedContentIDs(among:) returns only the tombstoned candidates")
    func removedContentIDsAmongReturnsTombstonedCandidates() async throws {
        let fixture = try await Self.makeFixture(Self.abcDocs)
        try await fixture.engine.removeContent(id: Self.idA, now: Self.now)

        let store = CorpusIndexStateStore(storage: fixture.storage)
        let removed = try await store.removedContentIDs(among: [Self.idA, Self.idB, "missing"])
        #expect(removed == [Self.idA], "removedContentIDs(among:) returned \(removed); expected only \(Self.idA)")

        let none = try await store.removedContentIDs(among: [])
        #expect(none.isEmpty, "removedContentIDs(among: []) returned \(none)")
    }

    /// K-379 clock gate. `removeContent(id:now:)` stamps exactly the `now` it is given
    /// into the removed content's index-state `updatedAt`, beside the removed bit. The
    /// removal instant T is a whole millisecond and differs from the instant the row was
    /// indexed at, so a stamp taken from the index instant or from the wall clock fails.
    /// Every caller already passes `now`, so this gate passes before and after the
    /// removal of the `= Date()` default.
    @Test("K-379 clock gate: removeContent stamps exactly now into the tombstone's updatedAt")
    func k379ClockGateRemoveContentStampsTheCallerInstantIntoUpdatedAt() async throws {
        let fixture = try await Self.makeFixture(Self.abcDocs)
        // 3600.123 s is the instant of the Rust twin (NOW + 3_600_123 ms). The binary
        // double is off by far less than half a millisecond, so `epochMillis` rounds T
        // to the whole millisecond 3_600_123 past `now`.
        let removalInstant = Self.now.addingTimeInterval(3600.123)

        let indexedState = try await Self.indexState(Self.idA, fixture)
        let indexed = try #require(indexedState, "precondition: the fixture indexed \(Self.idA)")
        try #require(epochMillis(indexed.updatedAt) == epochMillis(Self.now),
                     "precondition: \(Self.idA) is stamped at the index instant before removal")
        try #require(epochMillis(removalInstant) != epochMillis(Self.now),
                     "precondition: the removal instant differs from the index instant")

        try await fixture.engine.removeContent(id: Self.idA, now: removalInstant)

        let stateA = try await Self.indexState(Self.idA, fixture)
        let tombstone = try #require(stateA, "precondition: removeContent leaves a \(Self.idA) state row")
        #expect(tombstone.isRemoved, "\(Self.idA) is not tombstoned after removeContent")
        #expect(epochMillis(tombstone.updatedAt) == epochMillis(removalInstant),
                "removeContent stamped \(epochMillis(tombstone.updatedAt)) ms into \(Self.idA)'s updatedAt; expected the removal instant \(epochMillis(removalInstant)) ms")
    }
}

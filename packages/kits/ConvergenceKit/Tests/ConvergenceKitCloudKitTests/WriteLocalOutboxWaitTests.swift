// WriteLocalOutboxWaitTests.swift
//
// Tests for the harness wait in TwoEstateFixture.writeLocal: it returns once the
// written row's own new outbox entry exists, not when the outbox count grows.

import Testing
import Foundation
import PersistenceKit
import SubstrateTypes
@testable import ConvergenceKit
@testable import ConvergenceKitCloudKit
@testable import ConvergenceKitCloudKitTestSupport

@Suite("TwoEstateFixture.writeLocal — waits for the row's own outbox entry")
struct WriteLocalOutboxWaitTests {

    /// A rewrite of a queued row replaces its outbox entry (coalescing on
    /// `(table, row_key)`), so the count stays at one. The wait must still return,
    /// because the row has a new entry id. A count test would run out its 30 s deadline.
    @Test("a coalesced rewrite of a queued row returns without the count growing")
    func coalescedRewriteReturns() async throws {
        let fixture = try await TwoEstateFixture.make()
        // No background drain, so nothing consumes the entries under test.
        await fixture.engineA.stateActor.detachDrainDebouncer()
        let id = UUID()

        try await fixture.writeA(row: ["id": .uuid(id), "title": .text("first"), "value": .int(1)])
        let first = try await OutboxStore.readBatch(from: fixture.storageA).map(\.id)
        #expect(first.count == 1)

        try await fixture.writeA(row: ["id": .uuid(id), "title": .text("second"), "value": .int(2)])
        let second = try await OutboxStore.readBatch(from: fixture.storageA).map(\.id)
        #expect(second.count == 1, "coalescing keeps one entry for the row")
        #expect(Set(second).isDisjoint(with: first), "the entry is the rewrite's own, with a fresh id")
        try await fixture.engineA.disable()
    }

    /// A queued entry for another row is not this write's entry.
    @Test("a leftover entry for another row does not satisfy the wait")
    func leftoverForAnotherRowDoesNotSatisfy() async throws {
        let fixture = try await TwoEstateFixture.make()
        await fixture.engineA.stateActor.detachDrainDebouncer()
        let other = UUID()
        let mine = UUID()

        try await fixture.writeA(row: ["id": .uuid(other), "title": .text("leftover"), "value": .int(1)])
        try await fixture.writeA(row: ["id": .uuid(mine), "title": .text("mine"), "value": .int(2)])

        let keys = Set(try await OutboxStore.readBatch(from: fixture.storageA).map(\.rowKey))
        #expect(keys == [other.uuidString, mine.uuidString], "each write waited for and got its own entry")
        try await fixture.engineA.disable()
    }
}

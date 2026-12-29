// FedDropByKeyTests.swift
//
// The Federation side of the erasure drop: `FedOutboxStore.deleteEntries(tableName:rowKeys:in:table:)`
// drops queued outbound entries of `_fed_outbox`, and
// `PendingSkewQueue.deleteEntries(tableName:rowKeys:in:sideTable:)` drops held
// schema-skew records of `_fed_pending_skew`, for one application table and a
// set of row keys, inside the caller's transaction. The side tables are named
// by the public `FederationSyncEngine.outboxTable` and
// `FederationSyncEngine.pendingSkewTable`.
//
// The gates pin, for each table: only the named (table, key) pairs go; a
// rolled-back transaction keeps them; unknown keys and an empty list drop
// nothing (an empty list touches no storage); a key stored in either port's
// spelling matches (Swift stores uppercase, Rust lowercase); and a storage
// error reaches the caller unchanged. The outbox also drops more keys than one
// `InList` chunk (900 values). The Federation outbox has no parked state, so
// it has no parked gate.
//
// CloudKit twins: `OutboxDropByKeyTests` and `SkewDropByKeyTests`. Rust twins
// carry the same names in snake_case.
//
// The outbox and skew tests are in FedDropByKeyTests+Outbox.swift and FedDropByKeyTests+Skew.swift; the
// helpers in FedDropByKeyFixtures.swift and FedDropByKeyTests+Fixtures.swift.

import Testing
@testable import ConvergenceKitFederation

@Suite("Federation: deleteEntries drops outbox and held skew records by (table, row keys) in the caller's transaction")
struct FedDropByKeyTests {

    // MARK: Public side-table names

    @Test("the public side-table names are _fed_outbox and _fed_pending_skew")
    func fedSideTableNamesArePublic() {
        #expect(FederationSyncEngine.outboxTable == "_fed_outbox")
        #expect(FederationSyncEngine.pendingSkewTable == "_fed_pending_skew")
        #expect(FederationSyncEngine.outboxTable == FederationStateActor.fedOutboxTable)
        #expect(FederationSyncEngine.pendingSkewTable == FederationStateActor.fedPendingSkewTable)
    }
}

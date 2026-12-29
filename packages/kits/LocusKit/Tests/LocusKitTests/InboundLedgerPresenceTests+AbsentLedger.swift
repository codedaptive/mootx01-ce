// InboundLedgerPresenceTests+AbsentLedger.swift
// InboundLedgerPresenceTests: G1, an absent ledger is tolerated under a typed refusal.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundLedgerPresenceTests {
    /// A typed refusal no text matcher knows: the shape an undeclared table
    /// takes once PersistenceKit refuses row ops on one.
    private static let undeclared = StorageError.invalidQuery(detail: "undeclared table: erasure_ledger")

    private func insertSync(_ base: ProbeStorage, _ entry: Entry, _ values: [String: TypedValue]) async throws {
        let storage = wrapper(base, entry)
        if inTransaction(entry) {
            try await storage.transaction(isolation: .serializable) { txn in
                _ = try await txn.rowStore.insertSync(table: "drawers", values: values)
            }
        } else {
            _ = try await storage.rowStore.insertSync(table: "drawers", values: values)
        }
    }

    // MARK: G1: an absent ledger is tolerated under a typed refusal

    @Test("G1: no erasure_ledger, and its query a typed refusal: writes, erase markers and tombstones stand",
          arguments: Entry.allCases)
    func absentLedgerIsToleratedWhateverItsError(entry: Entry) async throws {
        let base = try await ProbeStorage(schema: schema(ledger: false), failing: [Self.ledger: Self.undeclared])
        try await upsertSync(base, entry, drawer("live", "a live drawer"))
        try await insertSync(base, entry, drawer("inserted", "a new drawer"))
        #expect(try await count(base) == 2, "\(entry): both drawers written")

        try await upsertSync(base, entry, drawer("erased", "", tombstoned: true))
        let erased = try await base.base.rowStore.query(table: "drawers", where: key("erased"), orderBy: [],
                                                         limit: nil, offset: nil)
        #expect(erased.first?["tombstonedAt"].map { $0 != .null } == true, "\(entry): the erase marker stands")

        _ = try await base.base.rowStore.insert(table: "drawers", values: drawer("gone", "", tombstoned: true))
        #expect(try await deleteSync(base, entry, key("gone")) == 1, "\(entry): the tombstone deletes")

        // The tombstone check still runs without a ledger.
        _ = try await base.base.rowStore.insert(table: "drawers", values: drawer("gone-held", "", tombstoned: true))
        await expectThrows(.constraintViolation(detail: Self.refusal), "\(entry): tombstoned row refuses") {
            try await upsertSync(base, entry, drawer("gone-held", "resurrected"))
        }
    }
}

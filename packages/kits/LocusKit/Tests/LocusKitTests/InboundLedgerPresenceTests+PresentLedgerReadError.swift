// InboundLedgerPresenceTests+PresentLedgerReadError.swift
// InboundLedgerPresenceTests: G2, a present ledger whose read fails like an absent one propagates.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundLedgerPresenceTests {
    /// InMemory's own absent-table text, raised on a storage that has the table.
    private static let looksAbsent = StorageError.invalidQuery(detail: "query: table erasure_ledger not found")

    /// A row in the base's `erasure_ledger` for a drawer the gates never write,
    /// so "the ledger is unchanged" compares against a non-empty ledger.
    private func seedLedger(_ base: ProbeStorage) async throws {
        _ = try await base.base.rowStore.insert(table: Self.ledger, values: [
            "drawer_id": .text("another"), "erased_hlc": .hlc(HLC(physicalTime: 1, logicalCount: 0, nodeID: 1))])
    }

    // MARK: G2: a present ledger whose read fails like an absent one propagates

    @Test("G2: erasure_ledger present, its query failing with absent-table text: the write and the tombstone are refused",
          arguments: Entry.allCases)
    func presentLedgerReadErrorPropagates(entry: Entry) async throws {
        let base = try await ProbeStorage(schema: schema(ledger: true), failing: [Self.ledger: Self.looksAbsent])
        try await seedLedger(base)
        await expectThrows(Self.looksAbsent, "\(entry): drawer write") {
            try await upsertSync(base, entry, drawer("live", "a live drawer"))
        }
        #expect(try await count(base) == 0, "\(entry): nothing written")
        #expect(try await count(base, Self.ledger) == 1, "\(entry): the ledger is unchanged by the refused write")

        _ = try await base.base.rowStore.insert(table: "drawers", values: drawer("gone", "", tombstoned: true))
        await expectThrows(Self.looksAbsent, "\(entry): tombstone of a gone drawer") {
            _ = try await deleteSync(base, entry, key("gone"))
        }
        #expect(try await count(base) == 1, "\(entry): the gone row stays")
        #expect(try await count(base, Self.ledger) == 1, "\(entry): the ledger is unchanged by the refused tombstone")
    }
}

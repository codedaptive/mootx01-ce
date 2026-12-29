// InboundErasedDrawerGuardTests+TombstoneLedgering.swift
// InboundErasedDrawerGuardTests: rule 1, a peer's tombstone of an erased drawer ledgers it; and the same tombstones on an estate with no readable estate_uuid (rule 3).

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundErasedDrawerGuardTests {
    // MARK: Rule 1: a peer's tombstone of an erased drawer ledgers it

    /// Tombstone the drawer below the seam (content scrubbed, `tombstonedAt`
    /// set) with no ledger entry, as an estate holds it when the erase was not
    /// ledgered.
    private func tombstoneBelowSeam(_ f: Fixture, _ key: StoragePredicate) async throws {
        _ = try await f.raw.rowStore.update(table: "drawers",
            values: ["content": .text(""), "tombstonedAt": .timestamp(t(1_700_000_400))], where: key)
    }

    @Test("B1: a peer's tombstone of a drawer tombstoned with no ledger entry ledgers it; the pre-erase copy is then refused",
          arguments: [false, true])
    func deleteOfTombstonedDrawerIsLedgered(inMemory: Bool) async throws {
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            let preErase = try #require(try await storedRows(f).first)
            try await tombstoneBelowSeam(f, drawerKey)
            #expect(try await ledgerRows(f).isEmpty, "\(label): no ledger entry before the delete")
            #expect(try await deleteSync(f, entry) == 1, "\(label): the peer's delete removed the row")
            #expect(try await storedRows(f).isEmpty, "\(label): no drawers row")
            try await expectLedgered(f, as: Self.id, label)
            await expectRefused("\(label): pre-erase copy after the delete") {
                try await write(f, entry, insert: false, preErase)
            }
            #expect(try await storedRows(f).isEmpty, "\(label): still no drawers row")
            #expect(try await ledgerRows(f).count == 1, "\(label): ledger unchanged")
        }
    }

    /// The engine's tombstone predicate for a drawer: the id in every
    /// spelling (`StoragePredicate.idEq`).
    private func engineDelete(_ f: Fixture, _ entry: Entry, _ predicate: StoragePredicate) async throws -> Int {
        switch entry {
        case .seamDirect: return try await f.seam.rowStore.deleteSync(table: "drawers", where: predicate)
        case .seamTransaction:
            return try await f.seam.transaction(isolation: .serializable) { txn in
                try await txn.rowStore.deleteSync(table: "drawers", where: predicate)
            }
        case .ceilingDirect: return try await f.ceiling.rowStore.deleteSync(table: "drawers", where: predicate)
        case .ceilingTransaction:
            return try await f.ceiling.transaction(isolation: .serializable) { txn in
                try await txn.rowStore.deleteSync(table: "drawers", where: predicate)
            }
        }
    }

    @Test("rule 1: a drawer tombstoned by state alone, stored lowercase, deleted by the engine's every-spelling predicate, is ledgered as stored",
          arguments: [false, true])
    func deleteOfStateTombstonedLowercaseDrawerIsLedgered(inMemory: Bool) async throws {
        let lower = Self.id.lowercased()
        let column = Column(table: "drawers", name: "id")
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            try await f.store.addDrawer(drawer(lower), now: TestInstant.now)
            let held = try #require(try await f.raw.rowStore.query(table: "drawers", where: .eq(column, .text(lower)),
                                                                  orderBy: [], limit: 1, offset: nil).first)
            let adjective: Int64
            switch held["adjectiveBitmap"] {
            case .int(let bits)?, .bitmap(let bits)?: adjective = bits
            default: adjective = 0
            }
            // State tombstoned (bits 0-5), tombstonedAt left null.
            _ = try await f.raw.rowStore.update(table: "drawers",
                values: ["adjectiveBitmap": .bitmap((adjective & ~63) | Int64(State.tombstoned.rawValue))],
                where: .eq(column, .text(lower)))
            #expect(try await f.raw.rowStore.query(table: "drawers", where: .eq(column, .text(lower)),
                orderBy: [], limit: 1, offset: nil).first?["tombstonedAt"].map { $0 == .null } ?? true,
                "\(label): tombstonedAt null")
            let uuid = try #require(UUID(uuidString: Self.id))
            #expect(try await engineDelete(f, entry, .idEq(column, uuid)) == 1, "\(label): deleted")
            try await expectLedgered(f, as: lower, label)
        }
    }

    @Test("rule 1: a tombstone of a drawer the ledger already holds under the other spelling adds no entry",
          arguments: [false, true])
    func deleteOfAlreadyLedgeredDrawerAddsNoEntry(inMemory: Bool) async throws {
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            try await tombstoneBelowSeam(f, drawerKey)
            try await ErasureLedgerOps.recordErasure(rowStore: f.raw.rowStore, drawerId: Self.id.lowercased(),
                                                     erasedHlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1))
            #expect(try await engineDelete(f, entry, drawerKey) == 1, "\(label): deleted")
            try await expectLedgered(f, as: Self.id.lowercased(), label)
        }
    }

    @Test("control: a peer's tombstone of a live drawer deletes it and records no ledger entry",
          arguments: [false, true])
    func deleteOfLiveDrawerIsNotLedgered(inMemory: Bool) async throws {
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            #expect(try await deleteSync(f, entry) == 1, "\(label): the peer's delete removed the row")
            #expect(try await storedRows(f).isEmpty, "\(label): no drawers row")
            #expect(try await ledgerRows(f).isEmpty, "\(label): no ledger entry")
        }
    }

    @Test("rule 1: a tombstone whose predicate matches tombstoned and live drawers ledgers only the tombstoned ids",
          arguments: [false, true])
    func deleteOfMixedRowsLedgersOnlyTombstoned(inMemory: Bool) async throws {
        let gone = ["A1A1A1A1-A1A1-4A1A-8A1A-A1A1A1A1A1A1", "B2B2B2B2-B2B2-4B2B-8B2B-B2B2B2B2B2B2"]
        let live = ["C3C3C3C3-C3C3-4C3C-8C3C-C3C3C3C3C3C3", "E4E4E4E4-E4E4-4E4E-8E4E-E4E4E4E4E4E4"]
        let column = Column(table: "drawers", name: "id")
        let predicate = StoragePredicate.in(column, (gone + live).map { .text($0) })
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            for id in gone + live { try await f.store.addDrawer(drawer(id), now: TestInstant.now) }
            for id in gone { try await tombstoneBelowSeam(f, .idEq(column, id)) }
            let deleted: Int
            switch entry {
            case .seamDirect: deleted = try await f.seam.rowStore.deleteSync(table: "drawers", where: predicate)
            case .seamTransaction:
                deleted = try await f.seam.transaction(isolation: .serializable) { txn in
                    try await txn.rowStore.deleteSync(table: "drawers", where: predicate)
                }
            case .ceilingDirect: deleted = try await f.ceiling.rowStore.deleteSync(table: "drawers", where: predicate)
            case .ceilingTransaction:
                deleted = try await f.ceiling.transaction(isolation: .serializable) { txn in
                    try await txn.rowStore.deleteSync(table: "drawers", where: predicate)
                }
            }
            #expect(deleted == 4, "\(label): every matched row deleted")
            let ledgered = try await f.raw.rowStore.query(table: "erasure_ledger", where: nil, orderBy: [],
                                                          limit: nil, offset: nil)
                .compactMap { row -> String? in if case .text(let id)? = row["drawer_id"] { return id }; return nil }
            #expect(Set(ledgered) == Set(gone), "\(label): only the tombstoned ids are ledgered")
            #expect(ledgered.count == gone.count, "\(label): one entry each")
        }
    }

    @Test("rule 3: a peer's tombstone of a tombstoned drawer on an estate with no readable estate_uuid is refused",
          arguments: [false, true])
    func deleteOfTombstonedDrawerWithNoEstateIsRefused(inMemory: Bool) async throws {
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            try await tombstoneBelowSeam(f, drawerKey)
            try await dropEstateUUID(f)
            let before = try await snapshot(f)
            await expectNoEstateRefusal(label) { _ = try await deleteSync(f, entry) }
            #expect(try await snapshot(f) == before, "\(label): row still present, ledger empty")
            #expect(before.rows.count == 1 && before.ledger.isEmpty, "\(label): tombstoned row, empty ledger")
            // A live drawer owes no entry, so its delete reads no estate and stands.
            let live = "A2A2A2A2-A2A2-4A2A-8A2A-A2A2A2A2A2A2"
            try await f.store.addDrawer(drawer(live), now: TestInstant.now)
            #expect(try await engineDelete(f, entry, .idEq(Column(table: "drawers", name: "id"), live)) == 1,
                    "\(label): a live drawer still deletes")
            #expect(try await ledgerRows(f).isEmpty, "\(label): nothing ledgered")
        }
    }

    @Test("rule 1: a tombstone of a drawer the ledger already holds, on an estate with no readable estate_uuid, stands",
          arguments: [false, true])
    func deleteOfAlreadyLedgeredDrawerReadsNoEstate(inMemory: Bool) async throws {
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            try await tombstoneBelowSeam(f, drawerKey)
            try await ErasureLedgerOps.recordErasure(rowStore: f.raw.rowStore, drawerId: Self.id.lowercased(),
                                                     erasedHlc: HLC(physicalTime: 1, logicalCount: 0, nodeID: 1))
            try await dropEstateUUID(f)
            #expect(try await engineDelete(f, entry, drawerKey) == 1, "\(label): deleted")
            #expect(try await storedRows(f).isEmpty, "\(label): the row is gone")
            try await expectLedgered(f, as: Self.id.lowercased(), label)
        }
    }
}

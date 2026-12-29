// InboundErasedDrawerGuardTests+LedgerEdgeCases.swift
// InboundErasedDrawerGuardTests: ledgering edge cases: an unledgerable gone row (rule 2), each erase marker alone,
// and an erase whose write fails stays ledgered.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundErasedDrawerGuardTests {
    @Test("rule 2: a tombstone of a gone row whose stored id is neither text nor uuid is a typeMismatch on id; the row stays")
    func deleteOfGoneDrawerWithUnledgerableIDIsRefused() async throws {
        let drawers = TableDeclaration(name: "drawers", columns: [
            ColumnDeclaration(name: "id", type: .text, nullable: false),
            ColumnDeclaration(name: "content", type: .text, nullable: false),
            ColumnDeclaration(name: "tombstonedAt", type: .timestamp, nullable: true)],
            primaryKey: ["id"])
        let schema = SchemaDeclaration(kitID: "r7-unledgerable-delete-test", version: 1,
                                       tables: [drawers, ErasureLedgerSchema.ledgerTable])
        for entry in Entry.allCases {
            let base = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
            try await base.open(schema: schema)
            _ = try await base.rowStore.insert(table: "drawers",
                values: ["id": .int(7), "content": .text(""), "tombstonedAt": .timestamp(t(1_700_000_000))])
            let predicate = StoragePredicate.eq(Column(table: "drawers", name: "id"), .int(7))
            let seam = InboundSyncStorage(wrapping: base, now: TestInstant.clock)
            let ceiling = SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock)
            do {
                switch entry {
                case .seamDirect: _ = try await seam.rowStore.deleteSync(table: "drawers", where: predicate)
                case .seamTransaction:
                    _ = try await seam.transaction(isolation: .serializable) { txn in
                        try await txn.rowStore.deleteSync(table: "drawers", where: predicate)
                    }
                case .ceilingDirect: _ = try await ceiling.rowStore.deleteSync(table: "drawers", where: predicate)
                case .ceilingTransaction:
                    _ = try await ceiling.transaction(isolation: .serializable) { txn in
                        try await txn.rowStore.deleteSync(table: "drawers", where: predicate)
                    }
                }
                Issue.record("\(entry): the delete of an unledgerable gone row stood")
            } catch StorageError.typeMismatch(let column, let expected, let actual) {
                #expect(column == "id" && expected == .text && actual == "int", "\(entry)")
            } catch {
                Issue.record("\(entry): unexpected \(error)")
            }
            #expect(try await base.rowStore.count(table: "drawers", where: nil) == 1, "\(entry): the row stays")
            #expect(try await base.rowStore.count(table: "erasure_ledger", where: nil) == 0, "\(entry): nothing ledgered")
        }
    }

    @Test("each erase marker alone is ledgered: state only, tombstonedAt only, and tombstonedAt under another key case",
          arguments: [false, true])
    func eachEraseMarkerAloneIsLedgered(inMemory: Bool) async throws {
        // One estate serves every combination, each on its own drawer id: the
        // seam reads the ledger, the held row and the audit trail by drawer id,
        // so no combination meets another's erase. Each id keeps `Self.id`'s
        // upper-case hex letters, so its lowercase spelling differs.
        let f = try await fixture(inMemory: inMemory)
        var serial = 0
        for form in ["state only", "tombstonedAt only", "TombstonedAt key"] {
            for entry in Entry.allCases {
                for insert in [false, true] {
                    let label = "\(inMemory ? "in-memory" : "sqlite") \(form) \(entry) \(insert ? "insert" : "upsert")"
                    let id = "D7D7D7D7-D7D7-4D7D-8D7D-D7D7D7D7" + String(format: "%04X", serial)
                    serial += 1
                    try await f.store.addDrawer(drawer(id), now: TestInstant.now)
                    let peerCopy = try #require(try await storedRows(f, id: id).first)
                    var marker = peerCopy
                    switch form {
                    case "state only":
                        var adjective: Int64 = 0
                        switch marker["adjectiveBitmap"] {
                        case .int(let bits)?, .bitmap(let bits)?: adjective = bits
                        default: break
                        }
                        marker["adjectiveBitmap"] = .bitmap((adjective & ~63) | Int64(State.tombstoned.rawValue))
                        marker["tombstonedAt"] = .null
                    case "tombstonedAt only":
                        marker["tombstonedAt"] = .timestamp(t(1_700_000_400))
                    default:
                        marker["tombstonedAt"] = nil
                        marker["TombstonedAt"] = .timestamp(t(1_700_000_400))
                    }
                    // An insert needs the id unheld here; an upsert erases the held row.
                    if insert {
                        _ = try await f.raw.rowStore.delete(table: "drawers",
                                                            where: .idEq(Column(table: "drawers", name: "id"), id))
                    }
                    try await write(f, entry, insert: insert, marker)
                    try await expectLedgered(f, as: id, label, id: id)
                    #expect(try await deleteSync(f, entry, id: id) == 1, "\(label): the row deletes")
                    await expectRefused("\(label): pre-erase copy after the delete") {
                        try await write(f, entry, insert: false, peerCopy)
                    }
                }
            }
        }
    }

    @Test("a peer's erase whose write then fails, inside a caller's block that catches it, stays ledgered (ledger before write)",
          arguments: [false, true])
    func eraseWhoseWriteFailsStaysLedgered(inMemory: Bool) async throws {
        let label = inMemory ? "in-memory" : "sqlite"
        let f = try await fixture(inMemory: inMemory)
        try await f.store.addDrawer(drawer(), now: TestInstant.now)
        let peerCopy = try #require(try await storedRows(f).first)
        let held = try await storedRows(f)
        let marker = eraseMarker(peerCopy)
        // The guards pass (live, never accepted), the entry is inserted, then
        // the insert fails on the held row's primary key; the block commits.
        let failed = try await f.seam.transaction(isolation: .serializable) { txn -> Bool in
            do {
                _ = try await txn.rowStore.insertSync(table: "drawers", values: marker)
                return false
            } catch {
                return true
            }
        }
        #expect(failed, "\(label): the insert failed on the held row's key")
        #expect(try await storedRows(f) == held, "\(label): the held row is as it was")
        try await expectLedgered(f, as: Self.id, label)
        await expectRefused("\(label): a later copy") { try await write(f, .seamDirect, insert: false, peerCopy) }
    }
}

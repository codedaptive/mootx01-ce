// InboundErasedDrawerGuardTests+PeerEraseLedgered.swift
// InboundErasedDrawerGuardTests: a peer's erase applied here is ledgered (A to C), and D, a control,
// where S-3 refuses the erase and no ledger entry is written.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundErasedDrawerGuardTests {
    // MARK: A peer's erase applied here is ledgered

    @Test("A: a peer's erase of a live drawer is ledgered, so after a peer's delete the pre-erase copy is refused",
          arguments: [false, true])
    func appliedPeerEraseIsLedgered(inMemory: Bool) async throws {
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            let preErase = try #require(try await storedRows(f).first)
            try await write(f, entry, insert: false, eraseMarker(preErase))
            try await expectLedgered(f, as: Self.id, label)
            // A peer's tombstone removes the tombstoned row; S-3 skips a gone row.
            #expect(try await deleteSync(f, entry) == 1, "\(label): the peer's delete removed the row")
            #expect(try await storedRows(f).isEmpty, "\(label): no drawers row")
            await expectRefused("\(label): pre-erase copy after the delete") {
                try await write(f, entry, insert: false, preErase)
            }
            #expect(try await storedRows(f).isEmpty, "\(label): still no drawers row")
            #expect(try await ledgerRows(f).count == 1, "\(label): ledger unchanged")
        }
    }

    @Test("B: a peer's erase inserted for an id with no local row is ledgered; a later content insert is refused",
          arguments: [false, true])
    func insertedPeerEraseIsLedgered(inMemory: Bool) async throws {
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            let content = try #require(try await storedRows(f).first)
            _ = try await f.raw.rowStore.delete(table: "drawers", where: drawerKey)
            #expect(try await storedRows(f).isEmpty, "\(label): no local row")
            try await write(f, entry, insert: true, eraseMarker(content))
            try await expectLedgered(f, as: Self.id, label)
            _ = try await f.raw.rowStore.delete(table: "drawers", where: drawerKey)
            await expectRefused("\(label): content insert") { try await write(f, entry, insert: true, content) }
            #expect(try await storedRows(f).isEmpty, "\(label): no drawers row written")
        }
    }

    @Test("B (uuid id): an erase marker whose id is a uuid is ledgered by its uuidString; a later lowercase copy is refused",
          arguments: [false, true])
    func uuidIDPeerEraseIsLedgered(inMemory: Bool) async throws {
        let uuid = try #require(UUID(uuidString: Self.id))
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            var row = try #require(try await storedRows(f).first)
            _ = try await f.raw.rowStore.delete(table: "drawers", where: drawerKey)
            var marker = eraseMarker(row)
            marker["id"] = .uuid(uuid)
            try await write(f, entry, insert: true, marker)
            try await expectLedgered(f, as: uuid.uuidString, label)
            _ = try await f.raw.rowStore.delete(table: "drawers", where: drawerKey)
            row["id"] = .text(Self.id.lowercased())
            await expectRefused("\(label): lowercase copy") { try await write(f, entry, insert: true, row) }
            #expect(try await storedRows(f).isEmpty, "\(label): no drawers row written")
        }
    }

    @Test("C: erase ledgered under one letter case refuses the later copy under the other, either direction",
          arguments: [false, true])
    func ledgeredPeerEraseRefusesOtherSpelling(inMemory: Bool) async throws {
        for (eraseID, copyID) in [(Self.id.lowercased(), Self.id), (Self.id, Self.id.lowercased())] {
            for entry in [Entry.seamDirect, .ceilingTransaction] {
                let label = "\(inMemory ? "in-memory" : "sqlite") \(entry) \(eraseID == Self.id ? "upper" : "lower")"
                let f = try await fixture(inMemory: inMemory)
                try await f.store.addDrawer(drawer(), now: TestInstant.now)
                var row = try #require(try await storedRows(f).first)
                _ = try await f.raw.rowStore.delete(table: "drawers", where: drawerKey)
                row["id"] = .text(eraseID)
                try await write(f, entry, insert: true, eraseMarker(row))
                try await expectLedgered(f, as: eraseID, label)
                _ = try await f.raw.rowStore.delete(table: "drawers", where: drawerKey)
                row["id"] = .text(copyID)
                await expectRefused("\(label): other spelling") { try await write(f, entry, insert: false, row) }
                #expect(try await storedRows(f).isEmpty, "\(label): no drawers row written")
            }
        }
    }

    @Test("D: control: a peer's erase S-3 refuses (ever-accepted drawer) records no ledger entry",
          arguments: [false, true])
    func refusedPeerEraseIsNotLedgered(inMemory: Bool) async throws {
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            // Operational bit 31: the drawer was accepted on this device.
            let row = try #require(try await storedRows(f).first)
            let operational: Int64
            switch row["operationalBitmap"] {
            case .int(let bits)?, .bitmap(let bits)?: operational = bits
            default: operational = 0
            }
            _ = try await f.raw.rowStore.update(table: "drawers",
                values: ["operationalBitmap": .bitmap(operational | (1 << 31))], where: drawerKey)
            let held = try #require(try await storedRows(f).first)
            let before = try await snapshot(f)
            do {
                try await write(f, entry, insert: false, eraseMarker(held))
                Issue.record("\(label): S-3 admitted the erase of an ever-accepted drawer")
            } catch StorageError.constraintViolation(let detail) {
                #expect(detail == InboundSyncStorage.everAcceptedEraseRefusal, "\(label)")
            }
            #expect(try await snapshot(f) == before, "\(label): row unchanged, no ledger entry")
            #expect(before.ledger.isEmpty, "\(label): ledger empty")
        }
    }
}

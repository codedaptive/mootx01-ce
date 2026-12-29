// InboundErasedDrawerGuardTests+NoEstateRefusals.swift
// InboundErasedDrawerGuardTests: an erase marker refused for want of a readable estate_uuid (rule 3)
// or of a ledgerable id (rule 2).

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundErasedDrawerGuardTests {
    @Test("rule 3: an erase marker on an estate with no readable estate_uuid is refused: row unchanged, ledger empty",
          arguments: [false, true])
    func eraseMarkerWithNoEstateIsRefused(inMemory: Bool) async throws {
        for entry in Entry.allCases {
            let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
            let f = try await fixture(inMemory: inMemory)
            try await f.store.addDrawer(drawer(), now: TestInstant.now)
            let held = try #require(try await storedRows(f).first)
            try await dropEstateUUID(f)
            let before = try await snapshot(f)
            #expect(InboundSyncStorage.eraseLedgerNoEstateRefusal == Self.noEstateRefusal, "the constant's bytes")
            await expectNoEstateRefusal(label) { try await write(f, entry, insert: false, eraseMarker(held)) }
            #expect(try await snapshot(f) == before, "\(label): row unchanged, ledger empty")
            #expect(before.ledger.isEmpty, "\(label): ledger empty")
        }
    }

    @Test("rule 2: an erase marker whose id is neither text nor uuid is a typeMismatch on id, nothing written")
    func unledgerableIDEraseIsRefused() async throws {
        for inMemory in [false, true] {
            for entry in Entry.allCases {
                let label = "\(inMemory ? "in-memory" : "sqlite") \(entry)"
                let f = try await fixture(inMemory: inMemory)
                try await f.store.addDrawer(drawer(), now: TestInstant.now)
                var marker = eraseMarker(try #require(try await storedRows(f).first))
                marker["id"] = .int(42)
                let count = try await f.raw.rowStore.count(table: "drawers", where: nil)
                let before = try await snapshot(f)
                do {
                    try await write(f, entry, insert: true, marker)
                    Issue.record("\(label): the erase with an unledgerable id was applied")
                } catch StorageError.typeMismatch(let column, let expected, let actual) {
                    #expect(column == "id", "\(label)")
                    #expect(expected == .text, "\(label)")
                    #expect(actual == "int", "\(label)")
                } catch {
                    Issue.record("\(label): unexpected \(error)")
                }
                #expect(try await f.raw.rowStore.count(table: "drawers", where: nil) == count,
                        "\(label): no row written")
                #expect(try await snapshot(f) == before, "\(label): held row and ledger unchanged")
            }
        }
    }
}

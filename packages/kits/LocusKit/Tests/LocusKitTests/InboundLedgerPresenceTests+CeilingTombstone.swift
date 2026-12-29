// InboundLedgerPresenceTests+CeilingTombstone.swift
// InboundLedgerPresenceTests: G6, the ceiling's tombstone pre-read and forwarding.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundLedgerPresenceTests {
    // MARK: G6: the ceiling's tombstone pre-read and forwarding

    @Test("G6: the ceiling forwards a tombstone that matches no local row to the base",
          arguments: [Entry.ceilingDirect, Entry.ceilingTransaction])
    func ceilingForwardsATombstoneThatMatchesNoLocalRow(entry: Entry) async throws {
        let base = try await ProbeStorage(schema: schema(ledger: true))
        #expect(try await deleteSync(base, entry, table: "notes",
                                     .eq(Column(table: "notes", name: "id"), .text("absent"))) == 0)
        #expect(base.log.calls.contains("deleteSync notes"), "\(entry): the base's deleteSync was called")
    }

    @Test("G6: the ceiling's tombstone pre-read error refuses the delete before the base deletes (holding gate)",
          arguments: [Entry.ceilingDirect, Entry.ceilingTransaction])
    func ceilingPreReadErrorRefusesTheDelete(entry: Entry) async throws {
        let refusal = StorageError.invalidQuery(detail: "undeclared table: notes")
        let base = try await ProbeStorage(schema: schema(ledger: true), failing: ["notes": refusal])
        _ = try await base.base.rowStore.insert(table: "notes", values: ["id": .text("n"), "body": .text("a note")])
        await expectThrows(refusal, "\(entry)") {
            _ = try await deleteSync(base, entry, table: "notes",
                                     .eq(Column(table: "notes", name: "id"), .text("n")))
        }
        #expect(!base.log.calls.contains("deleteSync notes"), "\(entry): the base's deleteSync was never called")
        #expect(try await count(base, "notes") == 1, "\(entry): the note stays")
    }
}

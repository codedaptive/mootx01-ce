// InboundErasedDrawerGuardTests+Controls.swift
// InboundErasedDrawerGuardTests: controls: never-erased drawers, no ledger table, and non-drawer tables write.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
import SubstrateTypes
import Testing
@testable import LocusKit

extension InboundErasedDrawerGuardTests {
    // MARK: Controls

    @Test("control: a never-erased drawer writes, including beside an erased one")
    func neverErasedDrawerWrites() async throws {
        for entry in Entry.allCases {
            let f = try await fixture()
            _ = try await fileAndExpunge(f)
            let other = "E8E8E8E8-E8E8-4E8E-8E8E-E8E8E8E8E8E8"
            try await f.store.addDrawer(drawer(other), now: TestInstant.now)
            var sent = try #require(try await f.raw.rowStore.query(
                table: "drawers", where: .idEq(Column(table: "drawers", name: "id"), other),
                orderBy: [], limit: 1, offset: nil).first).values.filter { !$0.key.hasPrefix("g_") }
            sent["content"] = .text("a peer's edit of a live drawer")
            try await write(f, entry, insert: false, sent)
            let after = try #require(try await f.store.getDrawer(id: other))
            #expect(after.content == "a peer's edit of a live drawer", "\(entry): the live drawer took the write")
        }
    }

    /// A storage whose schema has no `erasure_ledger` (the seam wraps any
    /// base): a never-erased drawer still writes, a tombstoned one is still
    /// refused, an erase marker is written with nothing to record it in, and
    /// a non-drawer table carrying an erased drawer's id writes.
    @Test("control: without an erasure_ledger table, in memory and on SQLite, live drawers and other tables write")
    func noLedgerTableStillWrites() async throws {
        let drawers = TableDeclaration(name: "drawers", columns: [
            ColumnDeclaration(name: "id", type: .text, nullable: false),
            ColumnDeclaration(name: "content", type: .text, nullable: false),
            ColumnDeclaration(name: "tombstonedAt", type: .timestamp, nullable: true)],
            primaryKey: ["id"])
        let notes = TableDeclaration(name: "notes", columns: [
            ColumnDeclaration(name: "id", type: .text, nullable: false),
            ColumnDeclaration(name: "body", type: .text, nullable: false)],
            primaryKey: ["id"])
        let schema = SchemaDeclaration(kitID: "r7-no-ledger-test", version: 1, tables: [drawers, notes])

        let url = TestStorage.tempURL()
        let bases: [(String, any Storage)] = [
            ("in-memory", InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))),
            ("sqlite", TestStorage.sqlite(url))]
        for (name, base) in bases {
            try await base.open(schema: schema)
            for (label, storage) in [("seam", InboundSyncStorage(wrapping: base, now: TestInstant.clock) as any Storage),
                                     ("ceiling", SensitivityFilteredStorage(wrapping: base, now: TestInstant.clock))] {
                let live = "\(name)-\(label)-live"
                _ = try await storage.rowStore.upsertSync(table: "drawers",
                    values: ["id": .text(live), "content": .text("live"), "tombstonedAt": .null],
                    conflictColumns: ["id"])
                try await storage.transaction(isolation: .serializable) { txn in
                    _ = try await txn.rowStore.upsertSync(table: "drawers",
                        values: ["id": .text(live), "content": .text("live, edited"), "tombstonedAt": .null],
                        conflictColumns: ["id"])
                }
                let stored = try await base.rowStore.query(
                    table: "drawers", where: .eq(Column(table: "drawers", name: "id"), .text(live)),
                    orderBy: [], limit: nil, offset: nil)
                #expect(stored.first?["content"] == .text("live, edited"), "\(name) \(label): live drawer written")

                let gone = "\(name)-\(label)-gone"
                _ = try await base.rowStore.insert(table: "drawers",
                    values: ["id": .text(gone), "content": .text(""), "tombstonedAt": .timestamp(t(1_700_000_000))])
                await expectRefused("\(name) \(label): tombstoned, no ledger table") {
                    _ = try await storage.rowStore.upsertSync(table: "drawers",
                        values: ["id": .text(gone), "content": .text("resurrected"), "tombstonedAt": .null],
                        conflictColumns: ["id"])
                }

                // An erase marker with no ledger table: written, nothing recorded.
                let erased = "\(name)-\(label)-erased"
                _ = try await storage.rowStore.upsertSync(table: "drawers",
                    values: ["id": .text(erased), "content": .text(""),
                             "tombstonedAt": .timestamp(t(1_700_000_500))],
                    conflictColumns: ["id"])
                #expect(try await base.rowStore.count(
                    table: "drawers", where: .eq(Column(table: "drawers", name: "id"), .text(erased))) == 1,
                    "\(name) \(label): erase marker written without a ledger table")

                _ = try await storage.rowStore.insertSync(table: "notes",
                    values: ["id": .text(gone), "body": .text("a note on another table")])
                #expect(try await base.rowStore.count(
                    table: "notes", where: .eq(Column(table: "notes", name: "id"), .text(gone))) == 1,
                    "\(name) \(label): non-drawer table written")
            }
        }
    }

    @Test("control: a non-drawer table writes under an erased drawer's id")
    func nonDrawerTableWritesWithLedgeredID() async throws {
        let f = try await fixture()
        _ = try await fileAndExpunge(f)
        let other = "F9F9F9F9-F9F9-4F9F-8F9F-F9F9F9F9F9F9"
        // The ledger is itself a table: a peer's ledger row for another drawer
        // is a non-drawer write and is applied.
        _ = try await f.ceiling.rowStore.insertSync(table: "erasure_ledger",
            values: ["drawer_id": .text(other), "erased_hlc": .hlc(HLC(physicalTime: 2, logicalCount: 0, nodeID: 2))])
        #expect(try await f.raw.rowStore.count(table: "erasure_ledger",
            where: .eq(Column(table: "erasure_ledger", name: "drawer_id"), .text(other))) == 1)
    }
}

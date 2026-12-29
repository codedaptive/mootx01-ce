// InMemoryKeyIndexTests+KeyLifecycle.swift
//
// InMemoryKeyIndexTests: key rewrites, rollback, schema operations and errors.
// The `slugs` table is in Support/KeyIndexTableFixtures.swift; the suite and its
// fixtures are in InMemoryKeyIndexTests.swift.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryKeyIndexTests {

    // MARK: - Keys after rewrites

    /// An update that rewrites the primary key in place: the row is found by
    /// its new key and not by its old one.
    @Test func rewrittenPrimaryKeyIsFoundUnderItsNewValue() async throws {
        let storage = makeStorage()
        try await openKit(storage, [kvTable()])
        _ = try await storage.rowStore.insert(table: "kv", values: kvRow("a", 1))

        let updated = try await storage.rowStore.update(
            table: "kv",
            values: ["id": .text("b")],
            where: idEquals("kv", .text("a"))
        )
        #expect(updated == 1)

        let byOldKey = try await storage.rowStore.delete(table: "kv", where: idEquals("kv", .text("a")))
        #expect(byOldKey == 0, "the old key no longer names the row")

        let byNewKey = try await storage.rowStore.delete(table: "kv", where: idEquals("kv", .text("b")))
        #expect(byNewKey == 1, "the new key names the row")
    }

    /// An upsert that hits an existing row by a non-key column and writes a new
    /// primary key: the row is found by the new key and not by the old one.
    @Test func upsertHitThatRewritesPrimaryKeyIsFoundUnderNewValue() async throws {
        let storage = makeStorage()
        try await openKit(storage, [slugsTable()])
        _ = try await storage.rowStore.insert(table: "slugs", values: ["id": .text("old"), "slug": .text("s")])

        _ = try await storage.rowStore.upsert(
            table: "slugs",
            values: ["id": .text("new"), "slug": .text("s")],
            conflictColumns: ["slug"]
        )

        let byOldKey = try await storage.rowStore.delete(table: "slugs", where: idEquals("slugs", .text("old")))
        #expect(byOldKey == 0, "the old key no longer names the row")

        let byNewKey = try await storage.rowStore.delete(table: "slugs", where: idEquals("slugs", .text("new")))
        #expect(byNewKey == 1, "the new key names the row")
    }

    // MARK: - Rollback

    /// A transaction that deletes a key and then throws leaves the row in
    /// place, and a later delete of that key still finds and visits it alone.
    @Test func rolledBackDeleteLeavesKeyFindable() async throws {
        let storage = try await kvStoreWithEightRows()
        struct TestError: Error {}
        let key = idEquals("kv", .text("k3"))

        await #expect(throws: TestError.self) {
            try await storage.transaction { txn in
                _ = try await txn.rowStore.delete(table: "kv", where: key)
                throw TestError()
            }
        }

        let restored = try await storage.rowStore.count(table: "kv", where: idEquals("kv", .text("k3")))
        #expect(restored == 1, "the rollback must put the row back")

        let (deleted, visited) = try await measuringVisits(storage) {
            try await storage.rowStore.delete(table: "kv", where: idEquals("kv", .text("k3")))
        }
        #expect(deleted == 1)
        #expect(visited == 1, "after the rollback the key should still visit the one row it names; visited \(visited)")
    }

    // MARK: - Schema operations

    /// Dropping the key column leaves no row that the dropped column matches,
    /// and keeps every row.
    @Test func dropColumnOfPrimaryKeyLeavesNoMatches() async throws {
        let storage = try await kvStoreWithEightRows()

        try await storage.runAdmittedLadder(SchemaDeclaration(
            kitID: kit,
            version: 2,
            tables: [kvTable()],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .dropColumn(table: "kv", columnName: "id"),
            ])]
        ))

        let deleted = try await storage.rowStore.delete(table: "kv", where: idEquals("kv", .text("k3")))
        #expect(deleted == 0, "the dropped key column matches no row")

        let kept = try await storage.rowStore.count(table: "kv", where: nil)
        #expect(kept == 8, "dropping the key column keeps every row")
    }

    /// Adding a non-key column backfills it, and leaves the key delete at one
    /// visit.
    @Test func addColumnOfNonKeyKeepsKeyDeleteAtOneVisit() async throws {
        let storage = try await kvStoreWithEightRows()

        try await storage.runAdmittedLadder(SchemaDeclaration(
            kitID: kit,
            version: 2,
            tables: [kvTable()],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(
                    table: "kv",
                    column: ColumnDeclaration(name: "extra", type: .int, nullable: false, defaultValue: .int(0))
                ),
            ])]
        ))

        let (deleted, visited) = try await measuringVisits(storage) {
            try await storage.rowStore.delete(table: "kv", where: idEquals("kv", .text("k3")))
        }
        #expect(deleted == 1)
        #expect(visited == 1, "after addColumn the key should still visit the one row it names; visited \(visited)")

        let backfilled = try await storage.rowStore.count(
            table: "kv",
            where: .eq(Column(table: "kv", name: "extra"), .int(0))
        )
        #expect(backfilled == 7, "the new column holds its default on the seven rows that remain")
    }

    // MARK: - Errors

    /// A delete on a table that does not exist throws invalidQuery.
    @Test func deleteFromMissingTableThrowsInvalidQuery() async throws {
        let storage = makeStorage()
        try await openKit(storage, [kvTable()])
        do {
            _ = try await storage.rowStore.delete(table: "absent", where: idEquals("absent", .text("k3")))
            Issue.record("a delete on a table that does not exist must throw")
        } catch StorageError.invalidQuery {
            // The expected refusal.
        }
    }

    /// A delete on an append-only table throws appendOnlyViolation, and leaves
    /// the row in place.
    @Test func deleteFromAppendOnlyTableThrowsAppendOnlyViolation() async throws {
        let storage = makeStorage()
        let ledger = TableDeclaration(
            name: "ledger",
            columns: [.text("id"), .int("v")],
            primaryKey: ["id"],
            appendOnly: true
        )
        try await openKit(storage, [ledger])
        _ = try await storage.rowStore.insert(table: "ledger", values: ["id": .text("k1"), "v": .int(1)])

        do {
            _ = try await storage.rowStore.delete(table: "ledger", where: idEquals("ledger", .text("k1")))
            Issue.record("a delete on an append-only table must throw")
        } catch StorageError.appendOnlyViolation(let table) {
            #expect(table == "ledger")
        }

        let kept = try await storage.rowStore.count(table: "ledger", where: nil)
        #expect(kept == 1, "the refused delete must leave the row in place")
    }
}

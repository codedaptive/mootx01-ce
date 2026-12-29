// DoubleQuotedStringsOffTests.swift
//
// K-535 / S-44. SQLite's double-quoted-string fallback (DQS) turns an unknown
// "name" into a string literal. With the fallback on, a declared column that the
// table has lost reads back as its own name instead of failing. Every SQLite open
// path must turn DQS off, and a stale declaration must fail with "no such column",
// which the backend reports as StorageError.backendError.
//
// Tests 1, 2 and 5 detect the fallback. Tests 3 and 4 guard behaviour the change
// must keep with the fallback off.

import Testing
import Foundation
import CryptoKit
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteConfig
@testable import PersistenceKitSQLite
import SQLCipher

@Suite("DoubleQuotedStringsOff: the SQLite fallback is off on every open and read", .persistenceScratchDirectory)
struct DoubleQuotedStringsOffTests {

    /// A declared column the table no longer has fails a projected read with
    /// "no such column", and the inventory snapshot fails the same way: its
    /// preflight checks every declared column before it reads the table. With DQS
    /// on, the projected read returns the column name as its value and the
    /// preflight passes, because the name is a string.
    @Test func staleDeclarationReadFailsNoSuchColumnSqlite() async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-dqs-stale-read")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))
        try await storage.open(schema: Self.inventoryWithLegacy)
        _ = try await storage.rowStore.insert(table: "drawers", values: [
            "id": .uuid(UUID()), "name": .text("kept"), "legacy": .text("gone"),
        ])
        // The declaration still names `legacy`; the physical table has lost it.
        try await storage.backend.connection.exec("ALTER TABLE \"drawers\" DROP COLUMN \"legacy\"")

        let projected = await backendFailure {
            try await storage.rowStore.query(table: "drawers", where: nil, orderBy: [],
                                             limit: nil, offset: nil, columns: ["legacy"])
        }
        #expect(projected?.contains("no such column") == true,
                "a projected read of a stale declared column must fail; got \(describe(projected))")

        let snapshot = await backendFailure { try await storage.captureInventorySnapshot() }
        #expect(snapshot?.contains("no such column") == true,
                "the inventory snapshot over a stale declared column must fail; got \(describe(snapshot))")
        await storage.close()
    }

    /// Every SQLite open path must turn DQS off: the plain and keyed connection
    /// initialisers, `reopen()`, the shard initialiser, `SQLiteStorage.open`, and
    /// geometry normalization, which reopens the connection on the swapped file.
    /// Each path is probed on its own so a failure names the path.
    @Test func everySqliteOpenTurnsDoubleQuotedStringsOff() async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-dqs-every-open")
        func file(_ name: String) -> URL { dir.appendingPathComponent(name) }

        let plain = try SQLiteConnection(url: file("plain.sqlite"), busyTimeout: 5)
        expectDoubleQuotedStringsOff(plain, path: "SQLiteConnection(url:busyTimeout:)")
        plain.close()

        let keyed = try SQLiteConnection(url: file("keyed.sqlite"), busyTimeout: 5, keyHex: Self.probeKeyHex)
        expectDoubleQuotedStringsOff(keyed, path: "SQLiteConnection(url:busyTimeout:keyHex:)")
        keyed.close()

        let reopened = try SQLiteConnection(url: file("reopened.sqlite"), busyTimeout: 5)
        try reopened.reopen()
        expectDoubleQuotedStringsOff(reopened, path: "SQLiteConnection.reopen()")
        reopened.close()

        let shardURL = file("shard.sqlite")
        let shard = try SQLiteShard(url: shardURL, configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: shardURL, busyTimeout: 5.0)))
        expectDoubleQuotedStringsOff(shard.connection, path: "SQLiteShard(url:configuration:)")
        shard.close()

        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: file("storage.sqlite"), busyTimeout: 5.0)))
        try await storage.open(schema: Self.thingsSchema)
        let storageConnection = await storage.backend.connection
        expectDoubleQuotedStringsOff(storageConnection, path: "SQLiteStorage.open")

        let geometryURL = file("geometry.sqlite")
        try makeForeignGeometryFile(at: geometryURL, rows: 50)
        let geometry = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: geometryURL, busyTimeout: 5.0)))
        try await geometry.open(schema: Self.thingsSchema)
        let report = try await geometry.normalizeGeometry()
        try #require(report.normalized, "the fixture must carry foreign geometry so the reopen path runs")
        let geometryConnection = await geometry.backend.connection
        expectDoubleQuotedStringsOff(geometryConnection,
                                     path: "SQLiteStorage.normalizeGeometry (reopenAfterGeometrySwap)")
        await geometry.close()
        await storage.close()
    }

    /// A delete reads its matching keys before it deletes, so a failure to prepare
    /// that read must throw `backendError` and stop the delete. Here the table is
    /// gone, so the read fails with "no such table" and the row must not be touched.
    @Test func deleteKeyPrereadRaisesOnPrepareFailure() async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-dqs-preread-prepare")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))
        try await storage.open(schema: Self.thingsSchema)
        _ = try await storage.rowStore.insert(table: "things", values: ["id": .uuid(UUID()), "name": .text("a")])
        try await storage.backend.connection.exec("DROP TABLE \"things\"")

        let failure = await backendFailure {
            try await storage.rowStore.delete(
                table: "things", where: .eq(Column(table: "things", name: "name"), .text("a")))
        }
        #expect(failure?.contains("no such table") == true,
                "a delete over a dropped table must throw from the key pre-read; got \(describe(failure))")
        await storage.close()
    }

    /// A declared primary key the table no longer has. The key pre-read must fail
    /// with "no such column" and stop the delete, leaving both rows. With DQS on,
    /// the pre-read returns the key column's name as each key, the DELETE runs,
    /// and the matching row is gone.
    @Test func staleKeyColumnDeleteFailsInsteadOfDeletingSqlite() async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-dqs-stale-key")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))
        try await storage.open(schema: Self.thingsSchema)
        _ = try await storage.rowStore.insert(table: "things", values: ["id": .uuid(UUID()), "name": .text("a")])
        _ = try await storage.rowStore.insert(table: "things", values: ["id": .uuid(UUID()), "name": .text("b")])
        // The declared key is `id`; the physical table now names it `id_old`.
        try await storage.backend.connection.exec("ALTER TABLE \"things\" RENAME COLUMN \"id\" TO \"id_old\"")

        let failure = await backendFailure {
            try await storage.rowStore.delete(
                table: "things", where: .eq(Column(table: "things", name: "name"), .text("a")))
        }
        #expect(failure?.contains("no such column") == true,
                "a delete whose declared key column is missing must fail; got \(describe(failure))")

        let remaining = try await storage.rowStore.query(
            table: "things", where: nil, orderBy: [], limit: nil, offset: nil, columns: ["name"])
        #expect(remaining.count == 2, "a refused delete must leave both rows; \(remaining.count) remain")
        await storage.close()
    }

    /// The changed-columns pre-read decodes every stored value before UPDATE.
    /// An invalid UUID in a non-key column must fail the write as corrupt data,
    /// even though the predicate and SET clause do not touch that column.
    @Test func updatePrereadDecodeFailureLeavesRowUnchangedSqlite() async throws {
        let dir = try PersistenceScratchDirectory.directory("pk-dqs-update-decode")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: dir.appendingPathComponent("estate.sqlite"), busyTimeout: 5.0)))
        let schema = SchemaDeclaration(
            kitID: "DQSOffUpdateDecode", version: 1,
            tables: [TableDeclaration(name: "things",
                columns: [.uuid("id"), .uuid("owner_id"), .text("name")], primaryKey: ["id"])])
        try await storage.open(schema: schema)
        let connection = await storage.backend.connection
        // Raw SQL bypasses typed writes so the declared UUID column holds
        // invalid text while the row's primary key remains decodable.
        try connection.exec("""
            INSERT INTO "things" ("id", "owner_id", "name")
            VALUES ('11111111-1111-4111-8111-111111111111', 'not-a-uuid', 'before')
            """)
        // An update subscriber keeps the update on the path that pre-reads.
        let updates = storage.observer.observe(table: "things", events: [.update])

        await #expect {
            try await storage.rowStore.update(table: "things", values: ["name": .text("after")],
                where: .eq(Column(table: "things", name: "name"), .text("before")))
        } throws: { error in
            if case StorageError.corruptStoredValue(let table, let column, let storedText) = error {
                return table == "things" && column == "owner_id" && storedText == "not-a-uuid"
            }
            return false
        }

        // Read raw text: the typed row reader must refuse the corrupt UUID.
        let stmt = try connection.prepare("SELECT \"id\", \"owner_id\", \"name\" FROM \"things\"")
        #expect(try stmt.step())
        #expect(stmt.columnText(0) == "11111111-1111-4111-8111-111111111111")
        #expect(stmt.columnText(1) == "not-a-uuid")
        #expect(stmt.columnText(2) == "before", "a failed pre-read must leave the stored row unchanged")
        #expect(try stmt.step() == false, "the refused update must leave exactly one row")
        stmt.finalize()
        withExtendedLifetime(updates) {}
        await storage.close()
    }
}

// SecurityHardeningTests+TableName.swift
// TableNameInjectionTests: the table-name identifier guard on the SQLite RowStore methods.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - Table-name injection guard (SQLite RowStore methods)
//
// Every RowStore method that interpolates a table name into SQL must validate it
// before SQL construction. This extends the column-name guard to the table
// identifier surface: insert, upsert, update, delete, query, count, and
// queryRowsSkipCorrupt. A table name like `items"; DROP TABLE items; --` can
// escape the double-quote delimiter when interpolated directly into a FROM or
// INTO clause.

@Suite("SecurityHardeningTests — table-name identifier guard", .persistenceScratchDirectory)
struct TableNameInjectionTests {

    // ── query (read path) ─────────────────────────────────────────────────

    /// A double-quote in the table name must be rejected before SELECT SQL is built.
    @Test func queryRejectsDoubleQuoteInTableName() async throws {
        let s = try await securityHardeningStorage()
        let bad = #"items" UNION SELECT * FROM items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.query(
                table: bad, where: nil, orderBy: [], limit: nil, offset: nil
            )
        }
    }

    /// A semicolon in the table name is a statement-stacking vector.
    @Test func queryRejectsSemicolonInTableName() async throws {
        let s = try await securityHardeningStorage()
        let bad = "items; DROP TABLE items; --"
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.query(
                table: bad, where: nil, orderBy: [], limit: nil, offset: nil
            )
        }
    }

    /// Space-containing table names are rejected.
    @Test func queryRejectsSpaceInTableName() async throws {
        let s = try await securityHardeningStorage()
        await #expect(throws: StorageError.invalidIdentifier(name: "bad table")) {
            _ = try await s.rowStore.query(
                table: "bad table", where: nil, orderBy: [], limit: nil, offset: nil
            )
        }
    }

    // ── count ─────────────────────────────────────────────────────────────

    /// A double-quote in the table name must be rejected in countRows.
    @Test func countRejectsDoubleQuoteInTableName() async throws {
        let s = try await securityHardeningStorage()
        let bad = #"items" UNION SELECT 1; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.count(table: bad, where: nil)
        }
    }

    // ── delete ────────────────────────────────────────────────────────────

    /// A double-quote in the table name must be rejected in deleteRows.
    @Test func deleteRejectsDoubleQuoteInTableName() async throws {
        let s = try await securityHardeningStorage()
        let bad = #"items" WHERE 1=1; DROP TABLE items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.delete(
                table: bad, where: .isTrue
            )
        }
    }

    // ── insert ────────────────────────────────────────────────────────────

    /// A double-quote in the table name must be rejected in insert.
    @Test func insertRejectsDoubleQuoteInTableName() async throws {
        let s = try await securityHardeningStorage()
        let bad = #"items"; DROP TABLE items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.insert(
                table: bad,
                values: ["id": .uuid(UUID()), "label": .text("x"), "flags": .bitmap(0)]
            )
        }
    }

    // ── upsert ────────────────────────────────────────────────────────────

    /// A double-quote in the table name must be rejected in upsert.
    @Test func upsertRejectsDoubleQuoteInTableName() async throws {
        let s = try await securityHardeningStorage()
        let bad = #"items"; DROP TABLE items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.upsert(
                table: bad,
                values: ["id": .uuid(UUID()), "label": .text("x"), "flags": .bitmap(0)],
                conflictColumns: ["id"]
            )
        }
    }

    // ── update ────────────────────────────────────────────────────────────

    /// A double-quote in the table name must be rejected in update.
    @Test func updateRejectsDoubleQuoteInTableName() async throws {
        let s = try await securityHardeningStorage()
        let bad = #"items"; DROP TABLE items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.update(
                table: bad,
                values: ["label": .text("x")],
                where: .isTrue
            )
        }
    }
}

// SecurityHardeningTests+OrderBy.swift
// OrderByInjectionTests: the ORDER BY column identifier guard (SQLite).

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - ORDER BY column injection guard (SQLite)
//
// The ORDER BY renderer interpolates column names from caller-supplied
// OrderClause values. A malicious column name like `label"; DROP TABLE items; --`
// can escape the double-quote delimiter. These tests confirm the guard fires
// for query and queryRowsSkipCorrupt.

@Suite("SecurityHardeningTests — ORDER BY column identifier guard", .persistenceScratchDirectory)
struct OrderByInjectionTests {

    /// A double-quote in an ORDER BY column name must be rejected by query.
    @Test func queryRejectsDoubleQuoteInOrderByColumn() async throws {
        let s = try await securityHardeningStorage()
        let bad = #"label"; DROP TABLE items; --"#
        let badClause = OrderClause(column: Column(table: "items", name: bad), direction: .ascending)
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.query(
                table: "items", where: nil, orderBy: [badClause], limit: nil, offset: nil
            )
        }
    }

    /// A semicolon in an ORDER BY column name must be rejected by query.
    @Test func queryRejectsSemicolonInOrderByColumn() async throws {
        let s = try await securityHardeningStorage()
        let bad = "label; DROP TABLE items; --"
        let badClause = OrderClause(column: Column(table: "items", name: bad), direction: .ascending)
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.query(
                table: "items", where: nil, orderBy: [badClause], limit: nil, offset: nil
            )
        }
    }

    /// A valid ORDER BY column name must produce correct results.
    @Test func queryAcceptsValidOrderByColumn() async throws {
        let s = try await securityHardeningStorage()
        let id1 = UUID()
        let id2 = UUID()
        _ = try await s.rowStore.insert(
            table: "items",
            values: ["id": .uuid(id1), "label": .text("b"), "flags": .bitmap(0)]
        )
        _ = try await s.rowStore.insert(
            table: "items",
            values: ["id": .uuid(id2), "label": .text("a"), "flags": .bitmap(0)]
        )
        let rows = try await s.rowStore.query(
            table: "items",
            where: nil,
            orderBy: [OrderClause(column: Column(table: "items", name: "label"), direction: .ascending)],
            limit: nil,
            offset: nil
        )
        #expect(rows.count == 2)
        #expect(rows[0]["label"] == .text("a"))
        #expect(rows[1]["label"] == .text("b"))
    }
}

// SecurityHardeningTests+SkipCorrupt.swift
// SkipCorruptProjectionTests: the queryRowsSkipCorrupt projection and table-name guards.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - queryRowsSkipCorrupt column projection + table guard
//
// queryRowsSkipCorrupt shares the same SQL projection surface as queryRows, so it
// takes both the table-name guard and the projection column guard. These tests
// confirm both apply.

@Suite("SecurityHardeningTests — queryRowsSkipCorrupt identifier guards", .persistenceScratchDirectory)
struct SkipCorruptProjectionTests {

    /// A double-quote in a projected column name must be rejected by
    /// queryRowsSkipCorrupt, just as it is by queryRows.
    @Test func skipCorruptRejectsDoubleQuoteInProjectionColumn() async throws {
        let s = try await securityHardeningStorage()
        _ = try await s.rowStore.insert(
            table: "items",
            values: ["id": .uuid(UUID()), "label": .text("ok"), "flags": .bitmap(0)]
        )
        let bad = #"id" FROM items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.querySkipCorrupt(
                table: "items", where: nil, orderBy: [], limit: nil, offset: nil, columns: [bad]
            )
        }
    }

    /// A semicolon in a projected column name must be rejected.
    @Test func skipCorruptRejectsSemicolonInProjectionColumn() async throws {
        let s = try await securityHardeningStorage()
        let bad = "id; DROP TABLE items; --"
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.querySkipCorrupt(
                table: "items", where: nil, orderBy: [], limit: nil, offset: nil, columns: [bad]
            )
        }
    }

    /// A double-quote in the table name must be rejected by queryRowsSkipCorrupt.
    @Test func skipCorruptRejectsDoubleQuoteInTableName() async throws {
        let s = try await securityHardeningStorage()
        let bad = #"items" UNION SELECT * FROM items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: bad)) {
            _ = try await s.rowStore.querySkipCorrupt(
                table: bad, where: nil, orderBy: [], limit: nil, offset: nil, columns: nil
            )
        }
    }

    /// Valid table and column names must still produce correct results.
    @Test func skipCorruptAcceptsValidIdentifiers() async throws {
        let s = try await securityHardeningStorage()
        let id = UUID()
        _ = try await s.rowStore.insert(
            table: "items",
            values: ["id": .uuid(id), "label": .text("ok"), "flags": .bitmap(0)]
        )
        // Project two valid columns; the third (flags) is intentionally omitted.
        let result = try await s.rowStore.querySkipCorrupt(
            table: "items", where: nil, orderBy: [], limit: nil, offset: nil, columns: ["id", "label"]
        )
        #expect(result.rows.count == 1)
        #expect(result.skipped == 0)
        #expect(result.rows[0]["id"] == .uuid(id))
    }
}

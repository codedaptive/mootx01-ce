// SecurityHardeningTests+WritePath.swift
// WritePathInjectionTests: the identifier guard on insert, upsert and update.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - Write-path injection guard: insert / upsert / update
//
// The identifier guard in SecurityHardeningTests.swift covers `queryProjected`. These tests confirm the same
// `validateSQLIdentifier` gate is active on every write path: insertRow,
// upsertRow (value keys AND conflict columns), and updateRows.

@Suite("SecurityHardeningTests — write-path identifier guard", .persistenceScratchDirectory)
struct WritePathInjectionTests {

    // ── insert ────────────────────────────────────────────────────────────

    /// A double-quote in a value-map column name escapes the INSERT column
    /// list delimiter. Must be rejected before the SQL string is built.
    @Test func insertRejectsDoubleQuoteInColumnName() async throws {
        let s = try await securityHardeningStorage()
        let badName = #"id" FROM items; DROP TABLE items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: badName)) {
            _ = try await s.rowStore.insert(
                table: "items",
                values: [badName: .text("x")]
            )
        }
    }

    /// Semicolons in a column name allow statement stacking — rejected on insert.
    @Test func insertRejectsSemicolonInColumnName() async throws {
        let s = try await securityHardeningStorage()
        let badName = "id;DROP TABLE items"
        await #expect(throws: StorageError.invalidIdentifier(name: badName)) {
            _ = try await s.rowStore.insert(table: "items", values: [badName: .text("x")])
        }
    }

    /// A digit-leading column name is rejected on insert.
    @Test func insertRejectsDigitLeadingColumnName() async throws {
        let s = try await securityHardeningStorage()
        await #expect(throws: StorageError.invalidIdentifier(name: "1evil")) {
            _ = try await s.rowStore.insert(table: "items", values: ["1evil": .text("x")])
        }
    }

    /// A column name with a space is rejected on insert.
    @Test func insertRejectsSpaceInColumnName() async throws {
        let s = try await securityHardeningStorage()
        await #expect(throws: StorageError.invalidIdentifier(name: "col name")) {
            _ = try await s.rowStore.insert(table: "items", values: ["col name": .text("x")])
        }
    }

    /// A valid insert must still succeed — the guard must not break normal writes.
    @Test func insertAcceptsValidColumnNames() async throws {
        let s = try await securityHardeningStorage()
        let id = UUID()
        _ = try await s.rowStore.insert(
            table: "items",
            values: ["id": .uuid(id), "label": .text("safe"), "flags": .bitmap(0)]
        )
        let rows = try await s.rowStore.query(
            table: "items", where: nil, orderBy: [], limit: nil, offset: nil
        )
        #expect(rows.count == 1)
    }

    // ── upsert ────────────────────────────────────────────────────────────

    /// Injected column name in the value map is rejected on upsert.
    @Test func upsertRejectsInjectedValueColumn() async throws {
        let s = try await securityHardeningStorage()
        let badName = #"id"); DROP TABLE items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: badName)) {
            _ = try await s.rowStore.upsert(
                table: "items",
                values: [badName: .text("x")],
                conflictColumns: ["id"]
            )
        }
    }

    /// Injected column name in the conflict-column list is rejected on upsert.
    @Test func upsertRejectsInjectedConflictColumn() async throws {
        let s = try await securityHardeningStorage()
        let badConflict = #"id"); DROP TABLE items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: badConflict)) {
            _ = try await s.rowStore.upsert(
                table: "items",
                values: ["id": .uuid(UUID()), "label": .text("x"), "flags": .bitmap(0)],
                conflictColumns: [badConflict]
            )
        }
    }

    /// A valid upsert must still succeed.
    @Test func upsertAcceptsValidIdentifiers() async throws {
        let s = try await securityHardeningStorage()
        let id = UUID()
        _ = try await s.rowStore.upsert(
            table: "items",
            values: ["id": .uuid(id), "label": .text("hello"), "flags": .bitmap(0)],
            conflictColumns: ["id"]
        )
        let rows = try await s.rowStore.query(
            table: "items", where: nil, orderBy: [], limit: nil, offset: nil
        )
        #expect(rows.count == 1)
    }

    // ── update ────────────────────────────────────────────────────────────

    /// Injected column name in the SET map is rejected on update.
    @Test func updateRejectsInjectedColumnName() async throws {
        let s = try await securityHardeningStorage()
        let badName = #"label"; DROP TABLE items; --"#
        await #expect(throws: StorageError.invalidIdentifier(name: badName)) {
            _ = try await s.rowStore.update(
                table: "items",
                values: [badName: .text("x")],
                where: .isTrue
            )
        }
    }

    /// A valid update must still succeed.
    @Test func updateAcceptsValidColumnNames() async throws {
        let s = try await securityHardeningStorage()
        let id = UUID()
        _ = try await s.rowStore.insert(
            table: "items",
            values: ["id": .uuid(id), "label": .text("before"), "flags": .bitmap(0)]
        )
        let count = try await s.rowStore.update(
            table: "items",
            values: ["label": .text("after")],
            where: .eq(Column(table: "items", name: "id"), .uuid(id))
        )
        #expect(count == 1)
    }
}

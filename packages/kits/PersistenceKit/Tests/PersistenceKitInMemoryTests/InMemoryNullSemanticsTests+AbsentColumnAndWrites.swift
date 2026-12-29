// InMemoryNullSemanticsTests+AbsentColumnAndWrites.swift
//
// InMemoryNullSemanticsTests: a column added by a migration, and update and delete
// (gate 4). The suite and its fixtures are in InMemoryNullSemanticsTests.swift.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
@testable import PersistenceKitInMemory

extension InMemoryNullSemanticsTests {

    // MARK: - Absent column added by a migration

    /// A nullable column added by `addColumn` with no default is absent from
    /// every existing row, and each such row is UNKNOWN for a comparison on it.
    @Test func columnAddedLaterIsUnknownForComparisons() async throws {
        let storage = makeStorage()
        let base = TableDeclaration(name: nullsTableName, columns: [.text("id")], primaryKey: ["id"])
        try await storage.open(schema: SchemaDeclaration(kitID: kit, version: 1, tables: [base]))
        _ = try await storage.rowStore.insert(table: nullsTableName, values: ["id": .text("r1")])
        _ = try await storage.rowStore.insert(table: nullsTableName, values: ["id": .text("r2")])
        try await storage.runAdmittedLadder(SchemaDeclaration(
            kitID: kit,
            version: 2,
            tables: [base],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .addColumn(table: nullsTableName, column: ColumnDeclaration(name: "w", type: .int, nullable: true)),
            ])]
        ))

        #expect(try await queriedIDs(storage, .isNull(nullsCol("w"))) == ["r1", "r2"], "the added column reads as NULL")
        #expect(try await queriedIDs(storage, .neq(nullsCol("w"), .int(1))).isEmpty, "neq on the absent column is UNKNOWN")
        #expect(try await queriedIDs(storage, .eq(nullsCol("w"), .null)).isEmpty, "eq to NULL is UNKNOWN")
        #expect(try await queriedIDs(storage, .lt(nullsCol("w"), .int(1))).isEmpty, "lt on the absent column is UNKNOWN")
        #expect(try await queriedIDs(storage, .not(.eq(nullsCol("w"), .int(1)))).isEmpty, "not over UNKNOWN is UNKNOWN")
        #expect(try await storage.rowStore.count(table: nullsTableName, where: .neq(nullsCol("w"), .int(1))) == 0)
    }

    // MARK: - Gate 4: update and delete

    /// An update by `neq(v, 5)` touches only n2: the NULL rows are UNKNOWN.
    @Test func updateByNeqSkipsNullRows() async throws {
        let storage = try await fixtureStore()
        let affected = try await storage.rowStore.update(
            table: nullsTableName, values: ["s": .text("u")], where: .neq(nullsCol("v"), .int(5))
        )
        #expect(affected == 1, "only n2; got \(affected)")
        #expect(try await queriedIDs(storage, .eq(nullsCol("s"), .text("u"))) == ["n2"])
    }

    /// An update by `eq(v, NULL)` touches no row.
    @Test func updateByEqNullTouchesNothing() async throws {
        let storage = try await fixtureStore()
        let affected = try await storage.rowStore.update(
            table: nullsTableName, values: ["s": .text("u")], where: .eq(nullsCol("v"), .null)
        )
        #expect(affected == 0, "eq to NULL is UNKNOWN on every row; got \(affected)")
        #expect(try await queriedIDs(storage, .eq(nullsCol("s"), .text("u"))).isEmpty)
    }

    /// A delete by `neq(v, 5)` removes only n2 and keeps both NULL rows.
    @Test func deleteByNeqSkipsNullRows() async throws {
        let storage = try await fixtureStore()
        let removed = try await storage.rowStore.delete(table: nullsTableName, where: .neq(nullsCol("v"), .int(5)))
        #expect(removed == 1, "only n2; got \(removed)")
        #expect(try await queriedIDs(storage, .isTrue) == ["n1", "sn", "ab"])
    }

    /// A delete by `eq(v, NULL)` removes no row.
    @Test func deleteByEqNullRemovesNothing() async throws {
        let storage = try await fixtureStore()
        let removed = try await storage.rowStore.delete(table: nullsTableName, where: .eq(nullsCol("v"), .null))
        #expect(removed == 0, "eq to NULL is UNKNOWN on every row; got \(removed)")
        #expect(try await storage.rowStore.count(table: nullsTableName, where: nil) == 4)
    }
}

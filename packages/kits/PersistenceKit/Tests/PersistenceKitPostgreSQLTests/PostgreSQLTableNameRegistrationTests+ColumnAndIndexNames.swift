// PostgreSQLTableNameRegistrationTests+ColumnAndIndexNames.swift
//
// PostgreSQLTableNameRegistrationTests: C2, column and index names refused at registration
// and on migrate, and the reserved-word pass vector
// (PostgreSQLTableNameRegistrationTests.swift holds the suite).

import Foundation
import PersistenceKit
import PersistenceKitPostgreSQL
import PersistenceKitPostgreSQLTestSupport
import Testing

extension PostgreSQLTableNameRegistrationTests {
    // MARK: C2: column and index names, refused at registration
    /// C2 R1, open: a column named `a"b` on t_ok is refused with that exact
    /// name, and the database holds no table afterwards.
    @Test("C2 R1 open refuses a column named a\"b and creates no table", .freshPostgreSQLDatabase)
    func refusesColumnWithQuote() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let schema = SchemaDeclaration(kitID: "PGC2R1", version: 1,
                                           tables: [table("t_ok", columns: ["c_1", "a\"b"])])
            await expectRefused(named: "a\"b") { try await storage.open(schema: schema) }
        }
        #expect(try await tables(in: url).isEmpty)
    }

    /// C2 R2, open: a column named `bad-name` is refused with that exact name.
    @Test("C2 R2 open refuses a column named bad-name and creates no table", .freshPostgreSQLDatabase)
    func refusesColumnWithHyphen() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let schema = SchemaDeclaration(kitID: "PGC2R2", version: 1,
                                           tables: [table("t_ok", columns: ["c_1", "bad-name"])])
            await expectRefused(named: "bad-name") { try await storage.open(schema: schema) }
        }
        #expect(try await tables(in: url).isEmpty)
    }

    /// C2 R3, open: a column named `1col` (a leading digit) is refused with that
    /// exact name.
    @Test("C2 R3 open refuses a column named 1col and creates no table", .freshPostgreSQLDatabase)
    func refusesColumnWithLeadingDigit() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let schema = SchemaDeclaration(kitID: "PGC2R3", version: 1,
                                           tables: [table("t_ok", columns: ["c_1", "1col"])])
            await expectRefused(named: "1col") { try await storage.open(schema: schema) }
        }
        #expect(try await tables(in: url).isEmpty)
    }

    /// C2 R4, open: a column named `é` (U+00E9) is refused with that exact name.
    @Test("C2 R4 open refuses a column named e-acute and creates no table", .freshPostgreSQLDatabase)
    func refusesColumnWithNonASCIILetter() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let schema = SchemaDeclaration(kitID: "PGC2R4", version: 1,
                                           tables: [table("t_ok", columns: ["c_1", "\u{e9}"])])
            await expectRefused(named: "\u{e9}") { try await storage.open(schema: schema) }
        }
        #expect(try await tables(in: url).isEmpty)
    }

    /// C2 R5, open: an index named `idx"x` on t_ok(c_1) is refused with that
    /// exact name, and the database holds no table afterwards.
    @Test("C2 R5 open refuses an index named idx\"x and creates no table", .freshPostgreSQLDatabase)
    func refusesIndexNameWithQuote() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let schema = SchemaDeclaration(
                kitID: "PGC2R5", version: 1, tables: [table("t_ok", columns: ["c_1"])],
                indices: [IndexDeclaration(name: "idx\"x", table: "t_ok", columns: ["c_1"])])
            await expectRefused(named: "idx\"x") { try await storage.open(schema: schema) }
        }
        #expect(try await tables(in: url).isEmpty)
    }

    /// C2 R6, open: an index `idx_ok` on t_ok listing `c_1` and `c"d` is refused
    /// with the listed column `c"d`, and the database holds no table afterwards.
    @Test("C2 R6 open refuses an index listing column c\"d and creates no table", .freshPostgreSQLDatabase)
    func refusesIndexListingQuotedColumn() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let schema = SchemaDeclaration(
                kitID: "PGC2R6", version: 1, tables: [table("t_ok", columns: ["c_1"])],
                indices: [IndexDeclaration(name: "idx_ok", table: "t_ok", columns: ["c_1", "c\"d"])])
            await expectRefused(named: "c\"d") { try await storage.open(schema: schema) }
        }
        #expect(try await tables(in: url).isEmpty)
    }

    // MARK: C2 R7-R9: migration operations that carry a column or index name

    /// C2 R7, migrate: an addColumn named `x"y` on t_ok is refused with that
    /// exact name. The stored version stays at 1 and t_ok keeps its columns.
    @Test("C2 R7 migrate refuses an addColumn named x\"y and keeps the stored version at 1",
          .freshPostgreSQLDatabase)
    func refusesAddColumnWithQuote() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: SchemaDeclaration(
                kitID: "PGC2R7", version: 1, tables: [table("t_ok", columns: ["c_1"])]))
            let before = try await tOkColumns(in: url)
            let v2 = SchemaDeclaration(kitID: "PGC2R7", version: 2, tables: [table("t_ok", columns: ["c_1"])], migrations: [
                Migration(fromVersion: 1, toVersion: 2, operations: [
                    .addColumn(table: "t_ok", column: .text("x\"y", nullable: true)),
                ]),
            ])
            await expectRefused(named: "x\"y") { try await storage.migrate(to: v2) }
            #expect(try await storage.currentSchemaVersion() == 1)
            #expect(try await tOkColumns(in: url) == before)
        }
    }

    /// C2 R8, migrate: a renameColumn from `c_1` to `new-name` is refused with
    /// the target name. The source name is valid and is not the one reported.
    @Test("C2 R8 migrate refuses a renameColumn to new-name and keeps the stored version at 1",
          .freshPostgreSQLDatabase)
    func refusesRenameToHyphenatedColumn() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: SchemaDeclaration(
                kitID: "PGC2R8", version: 1, tables: [table("t_ok", columns: ["c_1"])]))
            let before = try await tOkColumns(in: url)
            let v2 = SchemaDeclaration(kitID: "PGC2R8", version: 2, tables: [table("t_ok", columns: ["c_1"])], migrations: [
                Migration(fromVersion: 1, toVersion: 2, operations: [
                    .renameColumn(table: "t_ok", from: "c_1", to: "new-name"),
                ]),
            ])
            await expectRefused(named: "new-name") { try await storage.migrate(to: v2) }
            #expect(try await storage.currentSchemaVersion() == 1)
            #expect(try await tOkColumns(in: url) == before)
        }
    }

    /// C2 R9, migrate: a dropIndex named `idx;drop` is refused with that exact
    /// name. The stored version stays at 1 and the table list is unchanged.
    @Test("C2 R9 migrate refuses a dropIndex named idx;drop and keeps the stored version at 1",
          .freshPostgreSQLDatabase)
    func refusesDropIndexWithSemicolon() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            try await storage.open(schema: SchemaDeclaration(
                kitID: "PGC2R9", version: 1, tables: [table("t_ok", columns: ["c_1"])]))
            let before = try await tables(in: url)
            let v2 = SchemaDeclaration(kitID: "PGC2R9", version: 2, tables: [table("t_ok", columns: ["c_1"])], migrations: [
                Migration(fromVersion: 1, toVersion: 2, operations: [.dropIndex(name: "idx;drop")]),
            ])
            await expectRefused(named: "idx;drop") { try await storage.migrate(to: v2) }
            #expect(try await storage.currentSchemaVersion() == 1)
            #expect(try await tables(in: url) == before)
        }
    }

    // MARK: C2 pass: reserved-word column and index names register and round-trip

    /// Pass vector: t_ok with columns `c_1`, `_c` and `order` (a reserved word,
    /// so the DDL must quote it), an index on `c_1` and an index on `order`.
    /// Registration succeeds, the table holds exactly those columns, and a row
    /// with a value in `order` reads back through the public rowStore.
    @Test("C2 pass: reserved-word column and index names register and a row round-trips",
          .freshPostgreSQLDatabase)
    func acceptsReservedWordColumnAndRoundTrips() async throws {
        guard let url = PostgreSQLTestDatabase.url else { return }
        try await withStorage(url) { storage in
            let schema = SchemaDeclaration(
                kitID: "PGC2Pass", version: 1,
                tables: [table("t_ok", columns: ["c_1", "_c", "order"])],
                indices: [
                    IndexDeclaration(name: "idx_t_ok_c_1", table: "t_ok", columns: ["c_1"]),
                    IndexDeclaration(name: "idx_t_ok_order", table: "t_ok", columns: ["order"]),
                ])
            try await storage.open(schema: schema)
            #expect(try await tOkColumns(in: url) == ["id", "c_1", "_c", "order"])

            _ = try await storage.rowStore.insert(table: "t_ok", values: [
                "id": .text("row-1"),
                "c_1": .text("one"),
                "_c": .text("two"),
                "order": .text("three"),
            ])
            let rows = try await storage.rowStore.query(
                table: "t_ok", where: .eq(Column(table: "t_ok", name: "id"), .text("row-1")))
            #expect(rows.count == 1)
            #expect(rows.first?["c_1"] == .text("one"))
            #expect(rows.first?["_c"] == .text("two"))
            #expect(rows.first?["order"] == .text("three"))
        }
    }
}

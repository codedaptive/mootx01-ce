// PartialIndexTests.swift
//
// `IndexDeclaration.predicate`: a partial index. Pinned:
//   1. The predicate renders with literals (DDL cannot bind), one fixed
//      spelling shared by both SQL dialects.
//   2. SQLite creates the index with that WHERE clause, on open, and a
//      repeat open is a no-op.
//   3. A query whose WHERE carries the index's terms, values bound as
//      parameters the way PersistenceKit compiles them, is answered from the
//      partial index; reads return the same rows as without it.
//   4. A predicate an index cannot hold is refused, not silently dropped.
//   5. `StoragePredicate.literal` compiles to the literal rendering with no
//      bindings, and a count written that way reads the partial index alone
//      (no table column in its bytecode) where the bound form re-checks the
//      table row; both backends count the same rows.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
@testable import PersistenceKitSQLite
import SQLite3
import Testing
import PersistenceKitTestSupport

@Suite("Partial index", .persistenceScratchDirectory)
struct PartialIndexTests {

    private static let held: StoragePredicate = .and([
        .gte(Column(table: "facts", name: "state"), .int(16)),
        .bitmaskAll(Column(table: "facts", name: "flags"), mask: 1 << 14),
    ])

    private static let schema = SchemaDeclaration(kitID: "PartialKit", version: 1, tables: [
        TableDeclaration(name: "facts", columns: [.text("id"), .int("state"), .bitmap("flags"), .text("note")],
                         primaryKey: ["id"]),
    ], indices: [IndexDeclaration(name: "idx_facts_held", table: "facts", columns: ["state", "id"], predicate: held)])

    @Test("the predicate renders with literals in one fixed spelling")
    func rendering() throws {
        #expect(try Self.schema.indices[0].predicateSQL()
                == "(\"state\" >= 16 AND (\"flags\" & 16384) = 16384)")
        let mixed = IndexDeclaration(name: "i", table: "t", columns: ["a"], predicate: .or([
            .eq(Column(table: "t", name: "name"), .text("o'brien")), .isNull(Column(table: "t", name: "gone")),
            .bitmaskNone(Column(table: "t", name: "flags"), mask: 3), .lt(Column(table: "t", name: "n"), .int(-2)),
        ]))
        #expect(try mixed.predicateSQL()
                == "(\"name\" = 'o''brien' OR \"gone\" IS NULL OR (\"flags\" & 3) = 0 OR \"n\" < -2)")
        #expect(try IndexDeclaration(name: "i", table: "t", columns: ["a"]).predicateSQL() == nil)
        do {
            _ = try StoragePredicate.isText(Column(table: "t", name: "a")).literalSQL()
            Issue.record("isText must be refused by literalSQL")
        } catch StorageError.invalidQuery {
        }
        #expect(throws: StorageError.self) {
            try IndexDeclaration(name: "i", table: "t", columns: ["a"],
                predicate: .in(Column(table: "t", name: "a"), [.int(1)])).predicateSQL()
        }
        #expect(throws: StorageError.self) {
            try IndexDeclaration(name: "i", table: "t", columns: ["a"],
                predicate: .eq(Column(table: "t", name: "a; DROP"), .int(1))).predicateSQL()
        }
    }

    @Test("SQLite creates the partial index and a matching parameterised query reads it")
    func sqliteUsesThePartialIndex() async throws {
        let directory = try PersistenceScratchDirectory.directory("partial-index")
        let url = directory.appendingPathComponent("estate.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        try await storage.open(schema: Self.schema)
        try await storage.open(schema: Self.schema)
        for i in 0..<300 {
            let held = i % 100 == 0
            _ = try await storage.rowStore.insert(table: "facts", values: [
                "id": .text(String(format: "f%03d", i)), "state": .int(held || i % 3 == 0 ? 16 : 0),
                "flags": .bitmap(held ? 1 << 14 : 0), "note": .text("n")])
        }
        let order = [OrderClause(column: Column(table: "facts", name: "id"), direction: .ascending)]
        let rows = try await storage.rowStore.query(table: "facts", where: Self.held, orderBy: order, limit: 10, offset: nil)
        #expect(rows.compactMap { if case .text(let id) = $0["id"] { id } else { nil } } == ["f000", "f100", "f200"])
        #expect(try await storage.rowStore.count(table: "facts", where: Self.held) == 3)
        await storage.close()

        var db: OpaquePointer?
        #expect(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK)
        defer { sqlite3_close(db) }
        func column(_ sql: String, _ bindings: [Int64], _ column: Int32) -> [String] {
            var stmt: OpaquePointer?
            guard sqlite3_prepare_v2(db, sql, -1, &stmt, nil) == SQLITE_OK else { return [] }
            defer { sqlite3_finalize(stmt) }
            for (i, value) in bindings.enumerated() { sqlite3_bind_int64(stmt, Int32(i + 1), value) }
            var out: [String] = []
            while sqlite3_step(stmt) == SQLITE_ROW { out.append(String(cString: sqlite3_column_text(stmt, column))) }
            return out
        }
        let ddl = column("SELECT sql FROM sqlite_master WHERE name = 'idx_facts_held'", [], 0)
        #expect(ddl == ["CREATE INDEX \"idx_facts_held\" ON \"facts\" (\"state\", \"id\") WHERE (\"state\" >= 16 AND (\"flags\" & 16384) = 16384)"])
        let plan = column("EXPLAIN QUERY PLAN SELECT \"id\" FROM \"facts\" WHERE (\"state\" >= ? AND (\"flags\" & ?) = ?) ORDER BY \"id\" ASC LIMIT 10",
                          [16, 1 << 14, 1 << 14], 3)
        #expect(plan.contains { $0.contains("idx_facts_held") }, "plan: \(plan)")
    }

    @Test("the layout signature carries the partial predicate; a full index renders as before")
    func signature() {
        let text = Self.schema.layoutSignatureText()
        #expect(text.contains("index=idx_facts_held table=facts cols=state,id unique=0 where=(\"state\" >= 16 AND (\"flags\" & 16384) = 16384)\n"))
        let full = SchemaDeclaration(kitID: "PartialKit", version: 1, tables: Self.schema.tables,
            indices: [IndexDeclaration(name: "idx_facts_held", table: "facts", columns: ["state", "id"])])
        #expect(full.layoutSignatureText().contains("index=idx_facts_held table=facts cols=state,id unique=0\n"))
    }

    @Test("a literal predicate binds nothing and its count reads the partial index alone")
    func literalCountIsIndexOnly() async throws {
        let literal = StoragePredicate.literal(Self.held)
        let rendered = "(\"state\" >= 16 AND (\"flags\" & 16384) = 16384)"
        #expect(try literal.literalSQL() == rendered)
        let compiled = try SQLitePredicateCompiler.compile(.and([literal, .isNotNull(Column(table: "facts", name: "id"))]))
        #expect(compiled.sql == "((\(rendered)) AND \"id\" IS NOT NULL)")
        #expect(compiled.bindings.isEmpty)
        #expect(throws: StorageError.self) {
            try SQLitePredicateCompiler.compile(.literal(.in(Column(table: "facts", name: "id"), [.int(1)])))
        }

        let directory = try PersistenceScratchDirectory.directory("partial-index")
        let url = directory.appendingPathComponent("estate.sqlite")
        let storage = try SQLiteStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .sqlite(url: url, busyTimeout: 5.0)))
        let memory = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        try await storage.open(schema: Self.schema)
        try await memory.open(schema: Self.schema)
        for i in 0..<300 {
            let held = i % 100 == 0
            let values: [String: TypedValue] = [
                "id": .text(String(format: "f%03d", i)), "state": .int(held || i % 3 == 0 ? 16 : 0),
                "flags": .bitmap(held ? 1 << 14 : 0), "note": .text("n")]
            _ = try await storage.rowStore.insert(table: "facts", values: values)
            _ = try await memory.rowStore.insert(table: "facts", values: values)
        }
        #expect(try await storage.rowStore.count(table: "facts", where: literal) == 3)
        #expect(try await memory.rowStore.count(table: "facts", where: literal) == 3)
        await storage.close()

        var db: OpaquePointer?
        #expect(try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil) == SQLITE_OK)
        defer { sqlite3_close(db) }
        // Root pages of the table and the index, to tell their cursors apart.
        func root(_ name: String) -> Int64 {
            var stmt: OpaquePointer?
            sqlite3_prepare_v2(db, "SELECT rootpage FROM sqlite_master WHERE name = ?", -1, &stmt, nil)
            defer { sqlite3_finalize(stmt) }
            sqlite3_bind_text(stmt, 1, name, -1, unsafeBitCast(-1, to: sqlite3_destructor_type.self))
            return sqlite3_step(stmt) == SQLITE_ROW ? sqlite3_column_int64(stmt, 0) : -1
        }
        // The EXPLAIN bytecode of `sql`: whether the index is opened, and how
        // many `Column` reads hit a cursor opened on the table itself.
        func bytecode(_ sql: String, _ bindings: [Int64]) -> (index: Bool, tableColumns: Int) {
            var stmt: OpaquePointer?
            guard sqlite3_prepare_v2(db, "EXPLAIN " + sql, -1, &stmt, nil) == SQLITE_OK else { return (false, -1) }
            defer { sqlite3_finalize(stmt) }
            for (i, value) in bindings.enumerated() { sqlite3_bind_int64(stmt, Int32(i + 1), value) }
            var ops: [(String, Int64, Int64)] = []
            while sqlite3_step(stmt) == SQLITE_ROW {
                ops.append((String(cString: sqlite3_column_text(stmt, 1)), sqlite3_column_int64(stmt, 2), sqlite3_column_int64(stmt, 3)))
            }
            let tableCursors = Set(ops.filter { $0.0 == "OpenRead" && $0.2 == root("facts") }.map(\.1))
            return (ops.contains { $0.0 == "OpenRead" && $0.2 == root("idx_facts_held") },
                    ops.filter { $0.0 == "Column" && tableCursors.contains($0.1) }.count)
        }
        let literalCount = bytecode("SELECT COUNT(*) FROM \"facts\" WHERE (\(rendered))", [])
        #expect(literalCount.index && literalCount.tableColumns == 0, "literal: \(literalCount)")
        let boundCount = bytecode("SELECT COUNT(*) FROM \"facts\" WHERE (\"state\" >= ? AND (\"flags\" & ?) = ?)", [16, 1 << 14, 1 << 14])
        #expect(boundCount.index && boundCount.tableColumns > 0, "bound: \(boundCount)")
    }
}

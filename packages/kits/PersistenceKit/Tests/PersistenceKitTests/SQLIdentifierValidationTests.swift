// SQLIdentifierValidationTests.swift
//
// Pins the one identifier rule every port shares (R-85, contract section 1),
// through the public validateSQLIdentifier, and the declaration check every
// backend runs before it touches a schema (SchemaDeclaration.validateTableNames,
// contract section 2). The vectors are the strings the Rust port tests too,
// byte for byte.
//
// The rule is judged on the Unicode scalars of the input: ASCII letters, digits
// and underscore only, with a letter or underscore first. A refusal carries the
// input back unchanged, compared as UTF-8 bytes, so a validator that normalises
// its input cannot pass.

import Foundation
import PersistenceKit
import Testing

/// Names the rule accepts.
private let acceptedVectors = [
    "a", "_", "_a", "Z9", "A_b9", "A1_b", "ds_0123abcd", "ds_0123456789abcdef0123456789abcdef",
    "_storagekit_audit", "trg_t_ai",
]

/// Names the rule refuses. `q"` followed by U+0301 is the quote-joined-to-a-
/// combining-mark case: the quote scalar must be refused even though the mark
/// makes it part of a larger Character. `\u{e9}` and `\u{FF41}` are letters
/// that are not ASCII.
private let refusedVectors = [
    "", "1a", "9a", "a-b", "a b", "a\"b", "a;b", "a;DROP", "a.b", "a\u{0}b",
    "\"", "q\"\u{301}", "q\"\u{301}t", "\u{e9}", "\u{FF41}",
]

@Suite("SQL identifier validation")
struct SQLIdentifierValidationTests {

    /// A valid one-column table.
    private func table(_ name: String) -> TableDeclaration {
        TableDeclaration(name: name, columns: [.text("id")], primaryKey: ["id"])
    }

    /// A declaration with the given parts and a valid ASCII kit ID, so a refusal
    /// comes from the SQL identifier walk.
    private func schema(
        tables: [TableDeclaration] = [],
        indices: [IndexDeclaration] = [],
        migrations: [Migration] = []
    ) -> SchemaDeclaration {
        SchemaDeclaration(kitID: "IdentRule", version: 1, tables: tables, indices: indices, migrations: migrations)
    }

    /// Asserts that `body` throws invalidIdentifier naming `name`, compared as
    /// UTF-8 bytes. Any other error, or no error, fails the case.
    private func expectRefused(
        named name: String,
        sourceLocation: SourceLocation = #_sourceLocation,
        _ body: () throws -> Void
    ) {
        do {
            try body()
            Issue.record("the call accepted \(Array(name.unicodeScalars))", sourceLocation: sourceLocation)
        } catch StorageError.invalidIdentifier(let reported) {
            #expect(Array(reported.utf8) == Array(name.utf8),
                    "reported \(Array(reported.unicodeScalars)), expected \(Array(name.unicodeScalars))",
                    sourceLocation: sourceLocation)
        } catch {
            Issue.record("expected invalidIdentifier(name: \(name)), got \(error)", sourceLocation: sourceLocation)
        }
    }

    // MARK: V-ACCEPT and V-REFUSE

    /// V-ACCEPT: each accepted vector passes validateSQLIdentifier and returns
    /// normally.
    @Test("V-ACCEPT: validateSQLIdentifier returns normally for each accepted vector", arguments: acceptedVectors)
    func acceptsEveryAcceptedVector(_ name: String) throws {
        try validateSQLIdentifier(name)
    }

    /// V-REFUSE: each refused vector throws invalidIdentifier, and the payload
    /// is the input byte for byte.
    @Test("V-REFUSE: validateSQLIdentifier throws invalidIdentifier with the input for each refused vector",
          arguments: refusedVectors)
    func refusesEveryRefusedVector(_ name: String) {
        expectRefused(named: name) { try validateSQLIdentifier(name) }
    }

    // MARK: R7: SchemaDeclaration.validateTableNames() on the R1-R5 declarations

    /// R7 for R1: a table named `a"b` is the name validateTableNames reports,
    /// as the backends report it for the same declaration.
    @Test("R7 R1: validateTableNames reports the table a\"b")
    func r7ReportsQuoteInTable() {
        expectRefused(named: "a\"b") {
            try schema(tables: [table("a\"b")]).validateTableNames()
        }
    }

    /// R7 for R2: a table named `9abc`.
    @Test("R7 R2: validateTableNames reports the table 9abc")
    func r7ReportsLeadingDigitTable() {
        expectRefused(named: "9abc") {
            try schema(tables: [table("9abc")]).validateTableNames()
        }
    }

    /// R7 for R3: a valid table with an index on `bad-name` reports `bad-name`.
    @Test("R7 R3: validateTableNames reports an index on table bad-name")
    func r7ReportsIndexOnBadTable() {
        expectRefused(named: "bad-name") {
            try schema(
                tables: [table("t_ok")],
                indices: [IndexDeclaration(name: "idx_bad", table: "bad-name", columns: ["id"])]
            ).validateTableNames()
        }
    }

    /// R7 for R4: a migration whose createTable is named `x"y` reports `x"y`.
    @Test("R7 R4: validateTableNames reports a migration createTable named x\"y")
    func r7ReportsQuoteInMigrationCreateTable() {
        expectRefused(named: "x\"y") {
            try schema(
                tables: [table("t_ok")],
                migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [.createTable(table("x\"y"))])]
            ).validateTableNames()
        }
    }

    /// R7 for R5: with [`t_ok`, `a"b`, `9abc`] the report is `a"b`, the first
    /// failing name in declaration order.
    @Test("R7 R5: validateTableNames reports the first failing table in declaration order")
    func r7ReportsFirstFailingTable() {
        expectRefused(named: "a\"b") {
            try schema(tables: [table("t_ok"), table("a\"b"), table("9abc")]).validateTableNames()
        }
    }

    // MARK: R7: the order of the checks

    /// The tables are checked before the indices: a bad table named `a"b`
    /// is reported ahead of an index on `bad-name`, which sits later in the
    /// checks.
    @Test("R7 order: tables are checked before indices")
    func tablesBeforeIndices() {
        expectRefused(named: "a\"b") {
            try schema(
                tables: [table("a\"b")],
                indices: [IndexDeclaration(name: "idx_bad", table: "bad-name", columns: ["id"])]
            ).validateTableNames()
        }
    }

    /// The indices are checked before the migrations: an index on `bad-name`
    /// is reported ahead of a migration that creates `x"y`.
    @Test("R7 order: indices are checked before migrations")
    func indicesBeforeMigrations() {
        expectRefused(named: "bad-name") {
            try schema(
                indices: [IndexDeclaration(name: "idx_bad", table: "bad-name", columns: ["id"])],
                migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [.createTable(table("x\"y"))])]
            ).validateTableNames()
        }
    }

    /// Migrations are checked in array order: the first migration's bad name
    /// is reported ahead of the second migration's.
    @Test("R7 order: migrations are checked in array order")
    func migrationsInArrayOrder() {
        expectRefused(named: "first bad") {
            try schema(migrations: [
                Migration(fromVersion: 1, toVersion: 2, operations: [.dropTable(name: "first bad")]),
                Migration(fromVersion: 2, toVersion: 3, operations: [.dropTable(name: "second-bad")]),
            ]).validateTableNames()
        }
    }

    /// Operations within one migration are checked in array order: the earlier
    /// bad name is reported ahead of the later one.
    @Test("R7 order: operations within a migration are checked in array order")
    func operationsInArrayOrder() {
        expectRefused(named: "zz bad") {
            try schema(migrations: [
                Migration(fromVersion: 1, toVersion: 2, operations: [
                    .createTable(table("ok_one")),
                    .dropTable(name: "zz bad"),
                    .dropTable(name: "aa-bad"),
                ]),
            ]).validateTableNames()
        }
    }

    // MARK: R7: every operation that names a table

    /// Each operation kind that carries a table name is checked, and the name
    /// it carries is the one reported. A kind that skipped the check would let
    /// its bad name reach the SQL.
    @Test("R7: every operation that names a table is checked")
    func everyNamingOperationIsChecked() {
        let refusals: [(name: String, operation: SchemaOperation)] = [
            ("a b", .createTable(table("a b"))),
            ("a-b", .dropTable(name: "a-b")),
            ("a.b", .addColumn(table: "a.b", column: .text("c"))),
            ("a;DROP", .dropColumn(table: "a;DROP", columnName: "c")),
            ("9x", .renameColumn(table: "9x", from: "c", to: "d")),
            ("\u{e9}", .addIndex(IndexDeclaration(name: "idx", table: "\u{e9}", columns: ["id"]))),
            ("a\u{0}b", .rebuildTable(name: "a\u{0}b")),
        ]
        for (name, operation) in refusals {
            expectRefused(named: name) {
                try schema(migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [operation])])
                    .validateTableNames()
            }
        }
    }

    /// A declaration whose every name is a valid identifier passes, including
    /// `dropIndex` (its index name is a valid identifier) and `custom`, whose
    /// SQL is opaque and is not read, so it passes whatever it says.
    @Test("R7: a declaration whose every name is valid passes validateTableNames")
    func validDeclarationPasses() throws {
        let valid = SchemaDeclaration(
            kitID: "IdentRule", version: 2,
            tables: [table("ds_0123456789abcdef0123456789abcdef"), table("_storagekit_audit")],
            indices: [IndexDeclaration(name: "idx_ok", table: "trg_t_ai", columns: ["id"])],
            migrations: [Migration(fromVersion: 1, toVersion: 2, operations: [
                .createTable(table("A_b9")),
                .addColumn(table: "Z9", column: .text("c")),
                .renameColumn(table: "Z9", from: "c", to: "d"),
                .dropColumn(table: "Z9", columnName: "d"),
                .addIndex(IndexDeclaration(name: "idx_a", table: "a", columns: ["id"])),
                .dropIndex(name: "idx_a"),
                .rebuildTable(name: "_"),
                .dropTable(name: "trg_t_ai"),
                .custom(sqlite: nil, postgresql: nil),
                .custom(sqlite: "ALTER TABLE \"not an identifier\" ADD COLUMN x", postgresql: nil),
            ])])
        try valid.validateTableNames()
    }
}

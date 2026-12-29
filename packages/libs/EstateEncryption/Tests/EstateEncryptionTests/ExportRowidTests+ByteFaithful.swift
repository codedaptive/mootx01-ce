// ExportRowidTests+ByteFaithful.swift
//
// Vectors 11 to 14 of the export's ROWID PASS pin the byte-faithful rule: a source whose stored
// rows break its own declared schema (reachable only by forging the schema or by ignoring checks)
// either copies exactly or fails the export. Default lane.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// The statements that rewrite the stored SQL of `table` to `sql` and leave its
/// rows alone. The setup connection closes before the export opens the file, so
/// the export's fresh open parses the forged text. The forgery is what makes the
/// source break its own declared schema, which the vectors below depend on.
private func forgeSchema(table: String, to sql: String) -> [String] {
    [
        "PRAGMA writable_schema = ON;",
        "UPDATE sqlite_master SET sql = \(Migrator.sqlQuoted(sql)) WHERE name = \(Migrator.sqlQuoted(table));",
        "PRAGMA writable_schema = OFF;",
    ]
}

/// The `sql` text the source file stores for the object `name`. A forgery vector
/// checks it first, so a forgery that did not take cannot pass for the result
/// the forged schema should produce.
private func storedSQL(_ fixture: RowidExport, of name: String) throws -> [[RowidCell]] {
    try fixture.sourceRows("SELECT sql FROM sqlite_master WHERE name = \(Migrator.sqlQuoted(name))")
}

extension ExportRowidTests {
    /// Vector 11. The source holds the text values `'1'` and `'007'` under a
    /// column built without a type. The file is then forged to declare
    /// `v INTEGER`, which the pass's INSERT applies: it would store `'007'` as
    /// the integer 7. The rewritten-rows check compares every column with
    /// `quote()`, so that change fails the export at step `rowid`, and the
    /// failed export leaves no copy. The DELETE removes rowid 3, so the `'007'`
    /// row at rowid 2 is one the pass rewrites.
    @Test func v11_forgedIntegerAffinityOverTextRowsFailsTheExport() throws {
        let fixture = try RowidExport.makeSource(setup: [
            "CREATE TABLE af(v);",
            "INSERT INTO af(v) VALUES ('1'),('007'),('2');",
            "DELETE FROM af WHERE rowid = 3;",
        ] + forgeSchema(table: "af", to: "CREATE TABLE af(v INTEGER)"))
        defer { fixture.discard() }
        let stored = try storedSQL(fixture, of: "af")
        #expect(stored == [[.text("CREATE TABLE af(v INTEGER)")]], "premise: the forged schema is in the file")
        let rows = try fixture.sourceRows("SELECT rowid, quote(v) FROM af ORDER BY rowid")
        #expect(rows == [[.int(1), .text("'1'")], [.int(2), .text("'007'")]], "premise: the source keeps the text values")
        let failure = fixture.exportSQLiteFailure()
        #expect(failure?.step == "rowid", "step: \(failure?.step ?? "none")")
        #expect(
            failure?.detail == #"the rewritten rows of "af" differ from the source"#,
            "detail: \(failure?.detail ?? "none")")
        #expect(!FileManager.default.fileExists(atPath: fixture.copy.path), "a failed export leaves no copy")
    }

    /// Vector 11, indexed control. The same forged table with an index on `v` is
    /// not rewritten, because the pass skips indexed tables (criterion c). The
    /// `sqlcipher_export` copy stands, and the text values come through as they
    /// were stored.
    @Test func v11b_indexedForgedTableExportsItsRawRows() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE af2(v);",
            "CREATE INDEX af2_v ON af2(v);",
            "INSERT INTO af2(v) VALUES ('1'),('007'),('2');",
            "DELETE FROM af2 WHERE rowid = 3;",
        ] + forgeSchema(table: "af2", to: "CREATE TABLE af2(v INTEGER)"))
        defer { fixture.discard() }
        let query = "SELECT rowid, quote(v) FROM af2 ORDER BY rowid"
        let source = try fixture.sourceRows(query)
        let copy = try fixture.copyRows(query)
        #expect(source == [[.int(1), .text("'1'")], [.int(2), .text("'007'")]], "premise: the source keeps the text values")
        #expect(copy == source)
    }

    /// Vector 11, quoted name. The table is named `ds_"x y`, so the display form
    /// of the name carries an escaped quote. The detail is the display-quoted
    /// name written once: the `"` inside the name is `\"`, and the backslash is
    /// not escaped a second time.
    @Test func v11q_quotedForgedNameFailsWithTheDisplayQuotedName() throws {
        let name = handQuoted("ds_\"x y")
        let fixture = try RowidExport.makeSource(setup: [
            "CREATE TABLE \(name)(v);",
            "INSERT INTO \(name)(v) VALUES ('1'),('007'),('2');",
            "DELETE FROM \(name) WHERE rowid = 3;",
        ] + forgeSchema(table: "ds_\"x y", to: "CREATE TABLE \(name)(v INTEGER)"))
        defer { fixture.discard() }
        let stored = try storedSQL(fixture, of: "ds_\"x y")
        #expect(stored == [[.text("CREATE TABLE \(name)(v INTEGER)")]], "premise: the forged schema is in the file")
        let rows = try fixture.sourceRows("SELECT rowid, quote(v) FROM \(name) ORDER BY rowid")
        #expect(rows == [[.int(1), .text("'1'")], [.int(2), .text("'007'")]], "premise: the source keeps the text values")
        let failure = fixture.exportSQLiteFailure()
        #expect(failure?.step == "rowid", "step: \(failure?.step ?? "none")")
        #expect(
            failure?.detail == #"the rewritten rows of "ds_\"x y" differ from the source"#,
            "detail: \(failure?.detail ?? "none")")
        #expect(!FileManager.default.fileExists(atPath: fixture.copy.path), "a failed export leaves no copy")
    }

    /// Vector 12. The source holds two NULLs in a column the file is forged to
    /// declare `NOT NULL ON CONFLICT IGNORE`. The pass's INSERT drops those rows
    /// without an error, so the rewrite holds two rows where the source holds
    /// four. The count check fails the export at step `rowid`.
    @Test func v12_forgedNotNullIgnoreFailsTheExport() throws {
        let fixture = try RowidExport.makeSource(setup: [
            "CREATE TABLE nni(v);",
            "INSERT INTO nni(v) VALUES ('a'),(NULL),('b'),(NULL);",
        ] + forgeSchema(table: "nni", to: "CREATE TABLE nni(v NOT NULL ON CONFLICT IGNORE)"))
        defer { fixture.discard() }
        let stored = try storedSQL(fixture, of: "nni")
        #expect(stored == [[.text("CREATE TABLE nni(v NOT NULL ON CONFLICT IGNORE)")]], "premise: the forged schema is in the file")
        let rows = try fixture.sourceRows("SELECT rowid, quote(v) FROM nni ORDER BY rowid")
        #expect(
            rows == [[.int(1), .text("'a'")], [.int(2), .text("NULL")], [.int(3), .text("'b'")], [.int(4), .text("NULL")]],
            "premise: the source keeps the NULLs")
        let failure = fixture.exportSQLiteFailure()
        #expect(failure?.step == "rowid", "step: \(failure?.step ?? "none")")
        #expect(
            failure?.detail == #"the rewritten rows of "nni" differ from the source"#,
            "detail: \(failure?.detail ?? "none")")
        #expect(!FileManager.default.fileExists(atPath: fixture.copy.path), "a failed export leaves no copy")
    }

    /// Vector 13. The source holds a NULL in a column the file is forged to
    /// declare `NOT NULL ON CONFLICT REPLACE DEFAULT 'forged'`. The pass's INSERT
    /// stores `'forged'` in its place. The row count matches, so the value check
    /// is the one that fails the export, at step `rowid`.
    @Test func v13_forgedNotNullReplaceFailsTheExport() throws {
        let fixture = try RowidExport.makeSource(setup: [
            "CREATE TABLE nnr(v);",
            "INSERT INTO nnr(v) VALUES ('a'),(NULL),('b');",
        ] + forgeSchema(table: "nnr", to: "CREATE TABLE nnr(v NOT NULL ON CONFLICT REPLACE DEFAULT 'forged')"))
        defer { fixture.discard() }
        let stored = try storedSQL(fixture, of: "nnr")
        #expect(
            stored == [[.text("CREATE TABLE nnr(v NOT NULL ON CONFLICT REPLACE DEFAULT 'forged')")]],
            "premise: the forged schema is in the file")
        let rows = try fixture.sourceRows("SELECT rowid, quote(v) FROM nnr ORDER BY rowid")
        #expect(
            rows == [[.int(1), .text("'a'")], [.int(2), .text("NULL")], [.int(3), .text("'b'")]],
            "premise: the source keeps the NULL")
        let failure = fixture.exportSQLiteFailure()
        #expect(failure?.step == "rowid", "step: \(failure?.step ?? "none")")
        #expect(
            failure?.detail == #"the rewritten rows of "nnr" differ from the source"#,
            "detail: \(failure?.detail ?? "none")")
        #expect(!FileManager.default.fileExists(atPath: fixture.copy.path), "a failed export leaves no copy")
    }

    /// Vector 14. The source stores `-2` and `-4` under a `CHECK (v > 0)`, because
    /// `PRAGMA ignore_check_constraints` was on when they were inserted. The
    /// DELETE removes `-2`. The export must copy the survivors exactly: rowids
    /// 1, 3 and 4 and values 1, 3 and -4. The pass's own INSERT must not apply
    /// the CHECK the source ignored, so the export does not fail on `-4`.
    @Test func v14_checkViolatingRowsCopyWithTheirValuesAndRowids() throws {
        let fixture = try RowidExport.make(setup: [
            "CREATE TABLE ck(v INTEGER CHECK(v>0));",
            "PRAGMA ignore_check_constraints = ON;",
            "INSERT INTO ck(v) VALUES (1),(-2),(3),(-4);",
            "DELETE FROM ck WHERE rowid = 2;",
        ])
        defer { fixture.discard() }
        let expected: [[RowidCell]] = [
            [.int(1), .int(1)],
            [.int(3), .int(3)],
            [.int(4), .int(-4)],
        ]
        let query = "SELECT _rowid_, v FROM ck ORDER BY _rowid_"
        let source = try fixture.sourceRows(query)
        let copy = try fixture.copyRows(query)
        #expect(source == expected, "premise: the source keeps the rows the CHECK forbids")
        #expect(copy == expected)
    }
}

// EscapedErrorTextTests.swift
//
// Text read from an estate file (table names, index names, schema objects)
// reaches error messages and logs. Control characters and bidi controls in it
// can break a line or reorder what a reader sees, so the display form escapes
// them and the errors carry the escaped text. R-67: a list joined into display
// text quotes each entry, so a space or `=` inside a name cannot read as a
// second entry. These tests check the errors; the escape and the quoting
// themselves are in DisplayEscapeTests.swift. Default lane: unfenced.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// A plaintext database at `dir/source.sqlite` holding one table `t` (column
/// `v`) with two rows. The DDL is written by hand so the setup does not depend
/// on the quoter under test.
private func plaintextSource(in dir: URL) throws -> URL {
    let url = dir.appendingPathComponent("source.sqlite")
    let db = try Migrator.openRaw(path: url.path)
    defer { sqlite3_close_v2(db) }
    try Migrator.exec(db, sql: "CREATE TABLE t (v INTEGER);", step: "create")
    try Migrator.exec(db, sql: "INSERT INTO t VALUES (0);", step: "insert")
    try Migrator.exec(db, sql: "INSERT INTO t VALUES (1);", step: "insert")
    return url
}

/// The raw text of each row `PRAGMA integrity_check` returns for the database
/// at `path`, read on a plain connection. The expected input of the error
/// path, so the test does not depend on the wording of SQLite's findings.
private func integrityFindings(atPath path: String) throws -> [String] {
    let db = try Migrator.openRaw(path: path)
    defer { sqlite3_close_v2(db) }
    var stmt: OpaquePointer?
    try #require(sqlite3_prepare_v2(db, "PRAGMA integrity_check;", -1, &stmt, nil) == SQLITE_OK)
    defer { sqlite3_finalize(stmt) }
    var rows: [String] = []
    while sqlite3_step(stmt) == SQLITE_ROW {
        let count = Int(sqlite3_column_bytes(stmt, 0))
        let bytes = UnsafeRawPointer(sqlite3_column_text(stmt, 0))
            .map { Array(UnsafeRawBufferPointer(start: $0, count: count)) } ?? []
        rows.append(String(decoding: bytes, as: UTF8.self))
    }
    return rows
}

/// The text after `differing: ` in a `tableCountsDescription` result: the
/// entries alone, without the table count that prefixes them.
private func differingParts(_ text: String) -> String {
    guard let range = text.range(of: "differing: ") else { return text }
    return String(text[range.upperBound...])
}

/// Error text carries the escaped names: the step and detail of a `sqlite`
/// error, the sorted table list, and the schema-mismatch lists.
@Suite("Escaped error text")
struct EscapedErrorTextTests {
    /// A missing table whose name holds an ESC. The step and the detail both
    /// carry the escaped name, no raw ESC appears in the error, and the
    /// rendered text escapes the name exactly once.
    @Test func countRowsEscapesTheStepAndDetailOfAMissingTable() throws {
        let dir = try makeScratchDirectory(prefix: "ee-escape")
        defer { try? FileManager.default.removeItem(at: dir) }
        let db = try Migrator.openRaw(path: dir.appendingPathComponent("empty.sqlite").path)
        defer { sqlite3_close_v2(db) }
        do {
            _ = try Migrator.countRows(db, table: "x\u{1B}y")
            Issue.record("counting a table that does not exist must throw")
        } catch let error as Migrator.MigrationError {
            guard case let .sqlite(step, detail) = error else {
                Issue.record("expected a sqlite error, got \(error)")
                return
            }
            #expect(step == "count x\\u{001B}y", "step: \(step)")
            #expect(detail.contains("x\\u{001B}y"), "detail: \(detail)")
            #expect(!detail.contains("\u{1B}"), "detail carries a raw ESC: \(detail)")
            let text = error.description
            #expect(text.contains("x\\u{001B}y"), "description: \(text)")
            #expect(!text.contains("\\\\u{"), "description escapes twice: \(text)")
            #expect(!text.contains("\u{1B}"), "description carries a raw ESC: \(text)")
        }
    }

    /// Names are sorted by their raw bytes, then each is quoted and escaped
    /// (R-67). U+0001 sorts before `A`, so it is listed first. Sorting the
    /// escaped text would reverse the two, because `\` (0x5C) follows `A`
    /// (0x41).
    @Test func tableCountsDescriptionSortsRawNamesBeforeEscaping() {
        let counts: [Migrator.TableName: Int] = ["\u{1}z": 1, "A": 2]
        #expect(Migrator.tableCountsDescription(counts, versus: [:])
            == "2 tables; differing: \"\\u{0001}z\"=1 \"A\"=2")
    }

    /// A name present on one side only is quoted and escaped in its `=absent`
    /// entry too (R-67).
    @Test func tableCountsDescriptionEscapesAbsentNames() {
        let other: [Migrator.TableName: Int] = ["b\u{1B}": 3]
        #expect(Migrator.tableCountsDescription([:], versus: other)
            == "0 tables; differing: \"b\\u{001B}\"=absent")
    }

    /// R-67: a name holding a space and `=` must not pose as two entries. Each
    /// entry is quoted, so `{"a=1 b": 2}` and `{"a": 1, "b": 2}` differ. Before
    /// quoting, both rendered their entries as `a=1 b=2`, so a reader could not
    /// tell the two divergences apart. The count prefix differs too, so the
    /// second assertion compares only the entries after `differing: `.
    @Test func aNameWithSpaceAndEqualsCannotPoseAsTwoEntries() {
        let oneName: [Migrator.TableName: Int] = ["a=1 b": 2]
        let oneNameOther: [Migrator.TableName: Int] = ["a=1 b": 3]
        let twoNames: [Migrator.TableName: Int] = ["a": 1, "b": 2]
        let twoNamesOther: [Migrator.TableName: Int] = ["a": 0, "b": 0]
        let one = Migrator.tableCountsDescription(oneName, versus: oneNameOther)
        let two = Migrator.tableCountsDescription(twoNames, versus: twoNamesOther)
        #expect(one == "1 tables; differing: \"a=1 b\"=2", "\(one)")
        #expect(two == "2 tables; differing: \"a\"=1 \"b\"=2", "\(two)")
        #expect(differingParts(one) != differingParts(two), "entries: \(differingParts(one)) vs \(differingParts(two))")
    }

    /// Two indexes the copy lacks. The source text lists each one quoted and
    /// escaped (R-67), in source order (by type, then name bytes), joined by a
    /// single space.
    @Test func schemaMismatchEscapesEachMissingObject() throws {
        let dir = try makeScratchDirectory(prefix: "ee-escape")
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let src = try Migrator.openRaw(path: source.path)
        try Migrator.exec(src, sql: """
            CREATE INDEX "i\u{1B}x" ON t(v);
            CREATE INDEX "j\u{1B}y" ON t(v);
            """, step: "index")
        sqlite3_close_v2(src)
        let key = Data(repeating: 7, count: 32)
        let copy = dir.appendingPathComponent("copy.sqlite")
        try Migrator.exportEncryptedCopy(from: source, to: copy, key: key)
        let db = try Migrator.openRaw(path: copy.path, keyHex: Migrator.keyHex(key))
        try Migrator.exec(db, sql: """
            DROP INDEX "i\u{1B}x";
            DROP INDEX "j\u{1B}y";
            """, step: "drop")
        sqlite3_close_v2(db)
        do {
            _ = try Migrator.verifyEncryptedCopy(original: source, encryptedCopy: copy, key: key)
            Issue.record("a copy missing two indexes must fail verification")
        } catch let Migrator.MigrationError.verificationFailed(sourceText, _) {
            #expect(
                sourceText == "2 schema objects; missing from copy: \"index:i\\u{001B}x\" \"index:j\\u{001B}y\"",
                "\(sourceText)")
            #expect(!FileManager.default.fileExists(atPath: copy.path), "a failed copy is removed")
        }
    }

    /// The other side of the same list: an index only the copy holds. The
    /// source has no schema objects, so its text is the bare count, and the
    /// copy's entry is quoted and escaped after `not in source:` (R-67).
    @Test func schemaMismatchEscapesEachExtraObjectInTheCopy() throws {
        let dir = try makeScratchDirectory(prefix: "ee-escape")
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = try plaintextSource(in: dir)
        let key = Data(repeating: 7, count: 32)
        let copy = dir.appendingPathComponent("copy.sqlite")
        try Migrator.exportEncryptedCopy(from: source, to: copy, key: key)
        let db = try Migrator.openRaw(path: copy.path, keyHex: Migrator.keyHex(key))
        try Migrator.exec(db, sql: "CREATE INDEX \"k\u{1B}z\" ON t(v);", step: "index")
        sqlite3_close_v2(db)
        do {
            _ = try Migrator.verifyEncryptedCopy(original: source, encryptedCopy: copy, key: key)
            Issue.record("a copy holding an extra index must fail verification")
        } catch let Migrator.MigrationError.verificationFailed(sourceText, copyText) {
            #expect(sourceText == "0 schema objects", "\(sourceText)")
            #expect(
                copyText == "1 schema objects; not in source: \"index:k\\u{001B}z\"",
                "\(copyText)")
        }
    }

    /// R-67: integrity findings carry index and table names, so they are
    /// quoted like the other lists. Each finding is quoted and escaped exactly
    /// once by `integrityFindingsDescription`, which applies `quotedForDisplay`
    /// to each one. `assertIntegrity` stores that detail as given;
    /// `sqliteErrorEscapedDetail` escapes only the step. A second pass would
    /// turn `\u{` into `\\u{`, which the checks below reject.
    @Test func integrityFindingsAreQuotedAndEscapedOnce() throws {
        // The pure vector. The `; ` inside the first finding stays inside its
        // quotes, so it cannot read as a separator.
        let findings = ["row 1 missing from index i; x", "b\u{1B}"]
        let description = Migrator.integrityFindingsDescription(findings)
        #expect(
            description == "\"row 1 missing from index i; x\"; \"b\\u{001B}\"",
            "\(description)")
        #expect(
            description.components(separatedBy: "\\u{001B}").count == 2,
            "one escape for one ESC: \(description)")
        #expect(!description.contains("\\\\u{"), "escaped twice: \(description)")
        #expect(!description.contains("\u{1B}"), "raw ESC: \(description)")
        #expect(Migrator.integrityFindingsDescription([]) == "no result rows")

        // The error path. A plaintext file whose index `i<ESC>x` is defined on
        // column `w` while its b-tree was built on `v`, so `integrity_check`
        // reports rows missing from that index. The raw findings come from a
        // separate read of the same check.
        let dir = try makeScratchDirectory(prefix: "ee-escape")
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("corrupt.sqlite")
        let setup = try Migrator.openRaw(path: url.path)
        try Migrator.exec(setup, sql: """
            CREATE TABLE t (v INTEGER, w INTEGER);
            INSERT INTO t VALUES (0, 10);
            INSERT INTO t VALUES (1, 11);
            INSERT INTO t VALUES (2, 12);
            CREATE INDEX "i\u{1B}x" ON t(v);
            """, step: "create")
        // writable_schema re-points the stored definition without rebuilding
        // the index b-tree, which is the corruption the check must see.
        try Migrator.exec(setup, sql: """
            PRAGMA writable_schema = ON;
            UPDATE sqlite_master SET sql = 'CREATE INDEX "i\u{1B}x" ON t(w)'
                WHERE name = 'i\u{1B}x';
            PRAGMA writable_schema = OFF;
            """, step: "patch")
        sqlite3_close_v2(setup)

        let raw = try integrityFindings(atPath: url.path)
        try #require(!raw.isEmpty, "test premise: the corrupt index produces findings")
        let rawEscapes = raw.joined().unicodeScalars.filter { $0.value == 0x1B }.count
        #expect(rawEscapes > 0, "test premise: a finding carries a raw ESC: \(raw)")
        do {
            try Migrator.assertIntegrity(atPath: url.path)
            Issue.record("a corrupt index must fail the integrity check")
        } catch let Migrator.MigrationError.sqlite(step, detail) {
            #expect(step == "integrity_check", "step: \(step)")
            #expect(detail == Migrator.integrityFindingsDescription(raw), "detail: \(detail)")
            #expect(detail.contains("missing from index i\\u{001B}x"), "detail: \(detail)")
            #expect(!detail.contains("\\\\u{"), "escaped twice: \(detail)")
            #expect(!detail.contains("\u{1B}"), "raw ESC: \(detail)")
            // One output escape per raw ESC: the error escapes each finding once.
            let escapes = detail.components(separatedBy: "\\u{001B}").count - 1
            #expect(escapes == rawEscapes, "escapes \(escapes), raw ESCs \(rawEscapes): \(detail)")
        }
    }
}

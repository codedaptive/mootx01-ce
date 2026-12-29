// TableNameQuotingTests.swift
//
// Table names read from `sqlite_master` are data from the file under check.
// The count queries must quote them as identifiers, or a crafted name can
// rewrite the query and blind the verification gate. Default lane.
//
// The same file pins what the gate does with its copy when a headline count
// cannot be read: the copy is removed on that failure as on every other layer's,
// through `verifyEncryptedCopy` and through `migrate`.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption

private typealias Migrator = EstateEncryptionMigrator

/// A plaintext database holding `tables` (name, row count). Each name is
/// quoted by hand so the setup does not depend on the quoter under test.
private func databaseWithTables(_ tables: [(String, Int)]) throws -> URL {
    let dir = FileManager.default.temporaryDirectory
        .appendingPathComponent("ee-names-\(UUID().uuidString)", isDirectory: true)
    try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
    let url = dir.appendingPathComponent("names.sqlite")
    let db = try Migrator.openRaw(path: url.path)
    defer { sqlite3_close_v2(db) }
    for (name, rows) in tables {
        let quoted = "\"" + name.replacingOccurrences(of: "\"", with: "\"\"") + "\""
        try Migrator.exec(db, sql: "CREATE TABLE \(quoted) (v INTEGER);", step: "create")
        for i in 0..<rows {
            try Migrator.exec(db, sql: "INSERT INTO \(quoted) VALUES (\(i));", step: "insert")
        }
    }
    return url
}

@Suite("Table names are quoted as identifiers")
struct TableNameQuotingTests {
    @Test func quoterDoublesEmbeddedDoubleQuotes() {
        #expect(Migrator.sqlIdentifierQuoted("drawers") == "\"drawers\"")
        #expect(Migrator.sqlIdentifierQuoted("a\"b") == "\"a\"\"b\"")
        #expect(Migrator.sqlIdentifierQuoted("\"") == "\"\"\"\"")
        // A quote that a following combining mark (U+0301) joins into one
        // Character is still doubled: the quoter works on scalars, as Rust's
        // `str::replace` does on bytes. The U+0600-before vector is a parity and
        // regression vector; Character comparison already doubled that quote.
        // Compared as UTF-8 bytes, because `==` on String treats canonically
        // equivalent spellings as equal and Rust compares bytes.
        #expect(Array(Migrator.sqlIdentifierQuoted("a\"\u{301}b").utf8) == Array("\"a\"\"\u{301}b\"".utf8))
        #expect(Array(Migrator.sqlIdentifierQuoted("a\u{600}\"b").utf8) == Array("\"a\u{600}\"\"b\"".utf8))
    }

    /// `sqlQuoted` doubles every single quote, including one that a following
    /// combining mark (U+0301) joins into one Character. The U+0600 vectors are
    /// parity and regression vectors; Character comparison already handled them.
    /// The combining-mark vector is compared as UTF-8 bytes, as Rust compares.
    /// Rust twin: `sql_quoted_takes_a_str_and_doubles_single_quotes`.
    @Test func pathQuoterDoublesEverySingleQuote() {
        #expect(Migrator.sqlQuoted("a'b") == "'a''b'")
        #expect(Migrator.sqlQuoted("") == "''")
        #expect(Migrator.sqlQuoted("''") == "''''''")
        #expect(Array(Migrator.sqlQuoted("a'\u{301}b").utf8) == Array("'a''\u{301}b'".utf8))
        #expect(Migrator.sqlQuoted("a\u{600}'b") == "'a\u{600}''b'")
        #expect(Migrator.sqlQuoted("a\u{600}") == "'a\u{600}'")
    }

    @Test func aTableNameContainingADoubleQuoteIsCounted() throws {
        let url = try databaseWithTables([("a\"b", 3)])
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let db = try Migrator.openRaw(path: url.path)
        defer { sqlite3_close_v2(db) }
        #expect(try Migrator.countRows(db, table: "a\"b") == 3)
        let counts = try Migrator.allTableCounts(atPath: url.path)
        #expect(counts["a\"b"] == 3)
    }

    /// Unquoted, the crafted name turns the count into
    /// `SELECT COUNT(*) FROM "x" WHERE 0 --";`, which reports 0 for a table
    /// holding 3 rows, so a copy that lost those rows would still "match".
    @Test func aCraftedTableNameCannotBlindTheCountGate() throws {
        let crafted = "x\" WHERE 0 --"
        let url = try databaseWithTables([("x", 2), (crafted, 3)])
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let counts = try Migrator.allTableCounts(atPath: url.path)
        #expect(counts["x"] == 2)
        #expect(counts[Migrator.TableName(crafted)] == 3)
    }

    /// `\u{E9}` (NFC, C3 A9) and `e\u{301}` (NFD, 65 CC 81) are two tables to
    /// SQLite. Keyed by `String` they would be one key, and the table counted
    /// second would hide the first, so a copy that emptied it would match.
    @Test func canonicallyEquivalentTableNamesAreCountedSeparately() throws {
        let nfc = "\u{E9}", nfd = "e\u{301}"
        #expect(Array(nfc.utf8) != Array(nfd.utf8), "test premise: different bytes")
        let url = try databaseWithTables([(nfc, 3), (nfd, 2)])
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let counts = try Migrator.allTableCounts(atPath: url.path)
        #expect(counts.count == 2)
        #expect(counts[Migrator.TableName(nfc)] == 3)
        #expect(counts[Migrator.TableName(nfd)] == 2)
    }

    /// A NUL in a `sqlite_master` name never reaches the count: SQLite
    /// rejects the whole schema as malformed when the file is read.
    @Test func aTableNameContainingNulFailsClosedAtTheSchema() throws {
        let url = try databaseWithTables([("ab", 2)])
        defer { try? FileManager.default.removeItem(at: url.deletingLastPathComponent()) }
        let db = try Migrator.openRaw(path: url.path)
        try Migrator.exec(db, sql: """
            PRAGMA writable_schema = ON;
            UPDATE sqlite_master SET name = CAST(X'610062' AS TEXT) WHERE name = 'ab';
            PRAGMA writable_schema = OFF;
            """, step: "patch")
        sqlite3_close_v2(db)
        do {
            _ = try Migrator.allTableCounts(atPath: url.path)
            Issue.record("a NUL in a table name must fail closed")
        } catch let Migrator.MigrationError.sqlite(_, detail) {
            #expect(detail.contains("malformed database schema"), "\(detail)")
        }
    }

    /// Two tables whose names differ only in an invalid UTF-8 byte versus
    /// U+FFFD. A repairing decoder reads both as `a` + U+FFFD, counts that
    /// table twice and never counts `a\xFF`, so a copy that emptied `a\xFF`
    /// would "match". The enumeration must refuse the name instead.
    @Test func anInvalidUTF8TableNameFailsClosed() throws {
        let dir = FileManager.default.temporaryDirectory
            .appendingPathComponent("ee-names-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: dir) }
        let url = dir.appendingPathComponent("names.sqlite")
        let db = try Migrator.openRaw(path: url.path)
        // Raw bytes: a Swift String cannot carry 0xFF, so the DDL goes to
        // sqlite3_exec as a NUL-terminated byte buffer.
        var sql: [UInt8] = []
        for name in [[0x61, 0xFF], [0x61, 0xEF, 0xBF, 0xBD]] as [[UInt8]] {
            let quoted = [0x22] + name + [0x22]
            sql += Array("CREATE TABLE ".utf8) + quoted + Array(" (v INTEGER);".utf8)
            for i in 0..<3 {
                sql += Array("INSERT INTO ".utf8) + quoted + Array(" VALUES (\(i));".utf8)
            }
        }
        sql.append(0)
        let rc = sql.withUnsafeBufferPointer { buf in
            buf.baseAddress!.withMemoryRebound(to: CChar.self, capacity: buf.count) {
                sqlite3_exec(db, $0, nil, nil, nil)
            }
        }
        sqlite3_close_v2(db)
        #expect(rc == SQLITE_OK, "test premise: both tables created")
        do {
            let counts = try Migrator.allTableCounts(atPath: url.path)
            Issue.record("an invalid UTF-8 table name must fail closed, got \(counts)")
        } catch let Migrator.MigrationError.sqlite(step, detail) {
            #expect(step == "list tables")
            #expect(detail == "text is not valid UTF-8")
        }
    }

    /// Differing names are listed in byte order, then the missing ones, each
    /// quoted (R-67): `"a"` precedes `"a!"` by bytes, though `"a!"=1` sorts
    /// before `"a"=1` as text.
    @Test func theMismatchDescriptionListsNamesInByteOrder() {
        let counts: [Migrator.TableName: Int] = ["a": 1, "a!": 1, "b": 1]
        let other: [Migrator.TableName: Int] = ["a": 9, "a!": 9, "b": 9, "z": 1, "z!": 1]
        #expect(Migrator.tableCountsDescription(counts, versus: other)
            == "3 tables; differing: \"a\"=1 \"a!\"=1 \"b\"=1 \"z\"=absent \"z!\"=absent")
    }

    /// An index renamed from its NFC spelling to its NFD one in the copy is a
    /// different schema object to SQLite, and the gate must say so.
    @Test func aCanonicallyEquivalentIndexRenameFailsVerification() throws {
        // The four headline tables the gate's last layer counts, so only the
        // schema comparison can fail.
        let source = try databaseWithTables(
            [("t", 2), ("drawers", 1), ("kg_facts", 1), ("tunnels", 1), ("recall_trace", 1)])
        let dir = source.deletingLastPathComponent()
        defer { try? FileManager.default.removeItem(at: dir) }
        let nfc = "\u{E9}", nfd = "e\u{301}"
        let src = try Migrator.openRaw(path: source.path)
        try Migrator.exec(src, sql: "CREATE INDEX \"\(nfc)\" ON t(v);", step: "index")
        sqlite3_close_v2(src)
        let key = Data(repeating: 7, count: 32)
        let copy = dir.appendingPathComponent("copy.sqlite")
        try Migrator.exportEncryptedCopy(from: source, to: copy, key: key)
        let db = try Migrator.openRaw(path: copy.path, keyHex: Migrator.keyHex(key))
        try Migrator.exec(db, sql: "DROP INDEX \"\(nfc)\"; CREATE INDEX \"\(nfd)\" ON t(v);", step: "rename")
        sqlite3_close_v2(db)
        do {
            _ = try Migrator.verifyEncryptedCopy(original: source, encryptedCopy: copy, key: key)
            Issue.record("an NFC-to-NFD index rename must fail verification")
        } catch let Migrator.MigrationError.verificationFailed(sourceText, _) {
            // The schema layer caught it, not a later one.
            #expect(sourceText.contains("missing from copy:"), "\(sourceText)")
            #expect(!FileManager.default.fileExists(atPath: copy.path), "a failed copy is removed")
        }
    }

    /// A headline count that cannot be read. The source has no `recall_trace`, so the copy matches
    /// it table for table, and layers 1 to 3 pass. The last layer then reads `recall_trace` from the
    /// source and fails. That read runs after the layers whose failures delete the copy, so it must
    /// delete the copy too. Otherwise a retry could adopt a ciphertext file that never passed the
    /// gate. The source keeps its bytes.
    @Test func aHeadlineCountReadErrorDeletesTheCopy() throws {
        let source = try databaseWithTables([("drawers", 2), ("kg_facts", 1), ("tunnels", 1)])
        let dir = source.deletingLastPathComponent()
        defer { try? FileManager.default.removeItem(at: dir) }
        let before = try Data(contentsOf: source)
        // The name `migrate` gives an estate's encrypting copy: `<estate>.encrypting`.
        let copy = URL(fileURLWithPath: source.path + ".encrypting")
        let key = Data(repeating: 7, count: 32)
        try Migrator.exportEncryptedCopy(from: source, to: copy, key: key)
        do {
            _ = try Migrator.verifyEncryptedCopy(original: source, encryptedCopy: copy, key: key)
            Issue.record("a source without recall_trace must fail the headline count")
        } catch let Migrator.MigrationError.sqlite(step, _) {
            #expect(step == "count recall_trace", "\(step)")
        }
        for path in [copy.path, copy.path + "-wal", copy.path + "-shm", copy.path + "-journal"] {
            #expect(!FileManager.default.fileExists(atPath: path), "\(path) was left behind")
        }
        #expect(try Data(contentsOf: source) == before, "the original's bytes changed")
    }

    /// The same count failure through `migrate`. The gate runs inside `migrate` after the copy is
    /// made, so a failed gate must leave no `<estate>.encrypting` behind. The estate must still be at
    /// its path with its bytes unchanged. The daemon seam is `none`, so nothing is stopped or started.
    @Test func migrateLeavesNoEncryptingCopyWhenTheHeadlineCountReadFails() throws {
        let estate = try databaseWithTables([("drawers", 2), ("kg_facts", 1), ("tunnels", 1)])
        let dir = estate.deletingLastPathComponent()
        defer { try? FileManager.default.removeItem(at: dir) }
        let before = try Data(contentsOf: estate)
        let copy = URL(fileURLWithPath: estate.path + ".encrypting")
        do {
            _ = try Migrator.migrate(
                estateURL: estate, key: Data(repeating: 7, count: 32),
                daemon: Migrator.DaemonControl.none, trash: Migrator.retainOriginal)
            Issue.record("migrate must refuse an estate without recall_trace")
        } catch let Migrator.MigrationError.sqlite(step, _) {
            #expect(step == "count recall_trace", "\(step)")
        }
        #expect(!FileManager.default.fileExists(atPath: copy.path), "the encrypting copy was left behind")
        #expect(FileManager.default.fileExists(atPath: estate.path), "the estate left its path")
        #expect(try Data(contentsOf: estate) == before, "the estate's bytes changed")
    }
}

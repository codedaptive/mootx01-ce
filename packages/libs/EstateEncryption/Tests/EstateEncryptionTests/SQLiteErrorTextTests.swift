// SQLiteErrorTextTests.swift
//
// SQLiteErrorTextTests: the message `exec` reports for a failed statement
// (ER-1). Default lane. The scratch directory is EstateFileStateTests' `scratch()`.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption

private typealias Migrator = EstateEncryptionMigrator

@Suite("SQLite error text")
struct SQLiteErrorTextTests {
    /// ER-1: `exec` reports SQLite's own message for a failed statement, not the
    /// SQL. A syntax error's message quotes the token near the error (`SELEC`),
    /// so the blob literal `x'deadbeef'` later in the statement does not reach
    /// the error detail. The database is in memory, so the test writes no file.
    @Test func aSyntaxErrorReportsSQLitesMessageNotTheStatement() throws {
        let db = try Migrator.openRaw(path: ":memory:")
        defer { sqlite3_close_v2(db) }
        #expect(
            throws: Migrator.MigrationError.sqlite(step: "probe", detail: "near \"SELEC\": syntax error")
        ) {
            try Migrator.exec(db, sql: "SELEC x'deadbeef';", step: "probe")
        }
    }

    /// ER-1 (SPEC § 12): a destination whose path holds a NUL is refused before
    /// the ATTACH, with the error Rust's ATTACH gives for the same path
    /// (`export_refuses_a_destination_with_a_nul_and_leaks_no_key`): step
    /// `attach`, detail `unrecognized token: "'<path up to the NUL>"`.
    ///
    /// Foundation stores a NUL two ways, and both are covered. On this suite's
    /// scratch directory `appendingPathComponent("a\0b.sqlite")` drops the whole
    /// path (`absoluteString` is `file://`, `path` is `""`), so the path up to
    /// the NUL is empty and the detail is `unrecognized token: "'"`.
    /// `URL(fileURLWithPath:)` keeps the NUL: `path` reads it as `%00` and
    /// `path(percentEncoded: false)` holds the NUL itself, so the detail quotes
    /// the directory and `a`. Without the refusal the first export returns
    /// normally into a private temporary database and writes nothing, and the
    /// second creates a file literally named `a%00b.sqlite`. A single quote
    /// before the NUL appears doubled, because SQLite quotes the token as the
    /// statement spells it. The literal is built scalar by scalar, so a quote
    /// that a combining mark joins into one Character is still doubled and a
    /// Prepend character before the NUL is kept (the last two cases).
    ///
    /// Neither the error nor any directory entry carries the key text.
    @Test func aDestinationWithANulIsRefusedAndLeaksNoKey() throws {
        let dir = try EstateFileStateTests().scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = dir.appendingPathComponent("source.sqlite")
        let seed = try Migrator.openRaw(path: source.path)
        try Migrator.exec(seed, sql: "CREATE TABLE t (v INTEGER); INSERT INTO t VALUES (1);", step: "seed")
        sqlite3_close_v2(seed)
        let key = Data(repeating: 7, count: 32)
        let keyText = Migrator.keyHex(key)

        let emptied = dir.appendingPathComponent("a\u{0}b.sqlite")
        #expect(emptied.path == "")
        let kept = URL(fileURLWithPath: dir.path + "/a\u{0}b.sqlite")
        #expect(kept.path(percentEncoded: false).contains("\u{0}"))

        let cases: [(URL, String)] = [
            (emptied, "unrecognized token: \"'\""),
            (kept, "unrecognized token: \"'\(dir.path)/a\""),
            // A quote before the NUL is doubled, as the ATTACH literal spells it.
            (URL(fileURLWithPath: dir.path + "/it's\u{0}b.sqlite"),
             "unrecognized token: \"'\(dir.path)/it''s\""),
            // A Prepend character before the NUL stays in the quoted token.
            (URL(fileURLWithPath: dir.path + "/x\u{600}\u{0}b.sqlite"),
             "unrecognized token: \"'\(dir.path)/x\u{600}\""),
            // A quote followed by a combining mark is doubled.
            (URL(fileURLWithPath: dir.path + "/it'\u{301}s\u{0}b.sqlite"),
             "unrecognized token: \"'\(dir.path)/it''\u{301}s\""),
        ]
        for (destination, detail) in cases {
            var thrown: Error?
            do {
                try Migrator.exportEncryptedCopy(from: source, to: destination, key: key)
            } catch {
                thrown = error
            }
            #expect(thrown as? Migrator.MigrationError == .sqlite(step: "attach", detail: detail))
            if let thrown {
                #expect(!String(describing: thrown).contains(keyText))
                #expect(!String(reflecting: thrown).contains(keyText))
            }
            let entries = try FileManager.default.contentsOfDirectory(atPath: dir.path).sorted()
            #expect(entries == ["source.sqlite"])
        }
    }

    /// A destination whose name has a single quote followed by a combining mark
    /// exports: `sqlQuoted` doubles the quote, so the ATTACH parses and the copy
    /// is written there. Rust twin:
    /// `export_writes_a_destination_with_a_quote_before_a_combining_mark`.
    @Test func aDestinationWithAQuoteBeforeACombiningMarkExports() throws {
        let dir = try EstateFileStateTests().scratch()
        defer { try? FileManager.default.removeItem(at: dir) }
        let source = dir.appendingPathComponent("source.sqlite")
        let seed = try Migrator.openRaw(path: source.path)
        try Migrator.exec(seed, sql: "CREATE TABLE t (v INTEGER); INSERT INTO t VALUES (1);", step: "seed")
        sqlite3_close_v2(seed)
        let destination = URL(fileURLWithPath: dir.path + "/x'\u{301}s.sqlite")
        try Migrator.exportEncryptedCopy(from: source, to: destination, key: Data(repeating: 7, count: 32))
        #expect(FileManager.default.fileExists(atPath: destination.path))
    }
}

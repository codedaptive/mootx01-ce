// OpenRawKeyHexTests.swift
//
// `openRaw(path:keyHex:)` writes the key text into a `PRAGMA key` statement, so
// a key that is not exactly 64 hex characters could quote its way out of that
// statement. The call refuses such a key before the database is opened: it
// throws `sqlite(step: "keying", ...)` with a fixed detail, nothing is created
// at the path, and no SQL runs. These tests pin the refusal for a quote
// injection, for a non-hex string of the right length, for hex of the wrong
// length, and for an empty or non-ASCII key, and they pin the acceptance of a
// valid key in lowercase and uppercase.
// Default lane: unfenced.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator

/// The error `openRaw` must throw for a keyHex that is not 64 hex characters.
/// The detail is fixed text, so it never echoes the key.
private func refusal() -> Migrator.MigrationError {
    .sqlite(step: "keying", detail: "the key is not a 32-byte raw key")
}

/// The error `openRaw(path:keyHex:)` throws for this path and key, or nil when
/// it opens. A connection it opens is closed here, so no test leaks one. The
/// error is returned as `any Error` so a test sees whatever was thrown, even a
/// type other than `MigrationError`.
private func thrownByOpenRaw(path: String, keyHex: String) -> (any Error)? {
    do {
        let db = try Migrator.openRaw(path: path, keyHex: keyHex)
        sqlite3_close_v2(db)
        return nil
    } catch {
        return error
    }
}

/// The text `describeThrown` prints when `thrownByOpenRaw` returned no error.
private let noOpenError = "no error (the open succeeded)"

/// The injection key: a double quote, `;` and a second statement, then `--`,
/// which would hide the rest of an unquoted statement. It is right-padded with
/// `0` to 64 characters, so only the quoting, not the length, makes it invalid.
private func injectedKeyHex() -> String {
    let injection = "ab\"; DROP TABLE t; --"
    return injection + String(repeating: "0", count: 64 - injection.count)
}

/// The integer values of column `v` in table `t`, in rowid order, read on the
/// given connection. The SQL is a fixed literal, so no name from the test is
/// spliced into it.
private func storedValues(_ db: OpaquePointer) throws -> [Int64] {
    var stmt: OpaquePointer?
    try #require(
        sqlite3_prepare_v2(db, "SELECT v FROM t ORDER BY rowid;", -1, &stmt, nil) == SQLITE_OK)
    defer { sqlite3_finalize(stmt) }
    var values: [Int64] = []
    while sqlite3_step(stmt) == SQLITE_ROW {
        values.append(sqlite3_column_int64(stmt, 0))
    }
    return values
}

/// Whether a table named `t` exists in the plaintext database at `path`. The
/// check reads `sqlite_master` on a plain connection, so it does not depend on
/// the refusal under test beyond the file being left as it was.
private func tableTExists(atPath path: String) throws -> Bool {
    let db = try Migrator.openRaw(path: path)
    defer { sqlite3_close_v2(db) }
    var stmt: OpaquePointer?
    try #require(sqlite3_prepare_v2(
        db,
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name = 't';",
        -1, &stmt, nil) == SQLITE_OK)
    defer { sqlite3_finalize(stmt) }
    try #require(sqlite3_step(stmt) == SQLITE_ROW)
    return sqlite3_column_int64(stmt, 0) > 0
}

/// Refusal of a keyHex that is not exactly 64 hex characters, and acceptance of
/// a valid one. A refusal happens before `sqliteOpenV2`, so a refused path
/// stays absent and the SQL never runs.
@Suite("openRaw keyHex refusal")
struct OpenRawKeyHexTests {

    /// A quote injection on a path that does not exist. The refusal is the
    /// contract error, and the file is not created, which shows that no open
    /// and no SQL ran. The error text does not echo the injected text or the key.
    @Test func quoteInjectionIsRefusedAndCreatesNothing() throws {
        let dir = try makeScratchDirectory(prefix: "ee-openraw")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("fresh.sqlite").path
        let keyHex = injectedKeyHex()
        #expect(keyHex.count == 64, "test premise: the key is 64 characters, got \(keyHex.count)")
        #expect(!FileManager.default.fileExists(atPath: path), "test premise: the path starts absent")

        let thrown = thrownByOpenRaw(path: path, keyHex: keyHex)
        let migrationError = thrown as? Migrator.MigrationError
        #expect(migrationError == refusal(), "thrown: \(describeThrown(thrown, ifNone: noOpenError))")
        #expect(!FileManager.default.fileExists(atPath: path), "a refused open created \(path)")

        let text = describeThrown(thrown, ifNone: noOpenError)
        #expect(!text.contains("DROP"), "the error text echoes the injected SQL: \(text)")
        #expect(!text.contains("ab\""), "the error text echoes the injected quote: \(text)")
        #expect(!text.contains(keyHex), "the error text echoes the full key: \(text)")
    }

    /// The same injection against a plaintext database that already holds table
    /// `t`. Without the refusal the PRAGMA keys the plaintext file as a
    /// passphrase and the injected `DROP TABLE` fails with "file is not a
    /// database", so the table survives either way. The refusal assertion is
    /// what fails without the fix; the table check confirms the refused call
    /// leaves the existing file as it was.
    @Test func quoteInjectionIsRefusedAndLeavesAnExistingTableInPlace() throws {
        let dir = try makeScratchDirectory(prefix: "ee-openraw")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("plain.sqlite").path
        let setup = try Migrator.openRaw(path: path)
        try Migrator.exec(
            setup, sql: "CREATE TABLE t (v INTEGER); INSERT INTO t VALUES (1);", step: "create")
        sqlite3_close_v2(setup)

        let thrown = thrownByOpenRaw(path: path, keyHex: injectedKeyHex())
        #expect(thrown as? Migrator.MigrationError == refusal(), "thrown: \(describeThrown(thrown, ifNone: noOpenError))")

        let exists = try tableTExists(atPath: path)
        #expect(exists, "a refused open removed table t from \(path)")
    }

    /// 64 characters, none of them hex. The length is right, so only the
    /// character rule can refuse the key. The path must stay absent.
    @Test func sixtyFourNonHexCharactersAreRefusedAndCreateNothing() throws {
        let dir = try makeScratchDirectory(prefix: "ee-openraw")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("nonhex.sqlite").path
        let keyHex = String(repeating: "g", count: 64)

        let thrown = thrownByOpenRaw(path: path, keyHex: keyHex)
        #expect(thrown as? Migrator.MigrationError == refusal(), "thrown: \(describeThrown(thrown, ifNone: noOpenError))")
        #expect(!FileManager.default.fileExists(atPath: path), "a refused open created \(path)")
    }

    /// Lowercase hex of 63 and of 65 characters. Every character is hex, so only
    /// the length rule can refuse the key. The path must stay absent.
    @Test(arguments: [63, 65])
    func lowercaseHexOfTheWrongLengthIsRefusedAndCreatesNothing(length: Int) throws {
        let dir = try makeScratchDirectory(prefix: "ee-openraw")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("length\(length).sqlite").path
        let keyHex = String(String(repeating: "0123456789abcdef", count: 5).prefix(length))
        #expect(keyHex.count == length, "test premise: the key is \(length) characters, got \(keyHex.count)")

        let thrown = thrownByOpenRaw(path: path, keyHex: keyHex)
        #expect(thrown as? Migrator.MigrationError == refusal(), "length \(length): thrown \(describeThrown(thrown, ifNone: noOpenError))")
        #expect(!FileManager.default.fileExists(atPath: path), "length \(length): a refused open created \(path)")
    }

    /// An empty key, a fullwidth `Ａ` (U+FF21) before 63 `0`, and `e` with a
    /// combining acute (U+0301) before 63 `0`. The guard checks UTF-8 bytes
    /// against ASCII ranges. The fullwidth form is 64 Characters and
    /// `Character("\u{FF21}").isHexDigit` is true, so only a byte guard refuses
    /// it: a guard over `Character.isHexDigit` would admit it. The combining form
    /// (64 Characters, 65 scalars, 66 bytes) is refused by any correct guard and
    /// is here as a non-ASCII refusal check. Each is refused and the path stays
    /// absent.
    @Test(arguments: [
        "",
        "\u{FF21}" + String(repeating: "0", count: 63),
        "e\u{0301}" + String(repeating: "0", count: 63),
    ])
    func emptyAndNonASCIIKeysAreRefusedAndCreateNothing(keyHex: String) throws {
        let dir = try makeScratchDirectory(prefix: "ee-openraw")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("nonascii.sqlite").path

        let thrown = thrownByOpenRaw(path: path, keyHex: keyHex)
        #expect(
            thrown as? Migrator.MigrationError == refusal(),
            "keyHex \(keyHex.unicodeScalars.map { String($0.value, radix: 16) }): thrown \(describeThrown(thrown, ifNone: noOpenError))")
        #expect(!FileManager.default.fileExists(atPath: path), "a refused open created \(path)")
    }

    /// A valid 64-character key, as `keyHex` produces it. The file is created,
    /// a row is written, the connection closes, and a second open with the same
    /// key reads the row back.
    @Test func validLowercaseKeyCreatesAFileThatReopensWithTheSameKey() throws {
        let dir = try makeScratchDirectory(prefix: "ee-openraw")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("estate.sqlite").path
        let keyHex = Migrator.keyHex(Data(repeating: 7, count: 32))
        #expect(keyHex.count == 64, "test premise: keyHex is 64 characters, got \(keyHex.count)")

        let created = try Migrator.openRaw(path: path, keyHex: keyHex)
        try Migrator.exec(
            created, sql: "CREATE TABLE t (v INTEGER); INSERT INTO t VALUES (42);", step: "create")
        sqlite3_close_v2(created)

        let reopened = try Migrator.openRaw(path: path, keyHex: keyHex)
        defer { sqlite3_close_v2(reopened) }
        let values = try storedValues(reopened)
        #expect(values == [42], "read back \(values)")
    }

    /// SQLCipher reads the hex of `x'...'` case-insensitively, so the uppercase
    /// form of a key opens the file created with its lowercase form. The key is
    /// 0xAB repeated, not the 7 used above: `Data(repeating: 7)` has no letters
    /// in its hex, so its uppercase form would equal its lowercase form and the
    /// test would prove nothing.
    @Test func uppercaseKeyHexOpensTheFileCreatedWithTheLowercaseKey() throws {
        let dir = try makeScratchDirectory(prefix: "ee-openraw")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("upper.sqlite").path
        let lowerKeyHex = Migrator.keyHex(Data(repeating: 0xAB, count: 32))
        let upperKeyHex = lowerKeyHex.uppercased()
        #expect(upperKeyHex.count == 64, "test premise: uppercase keyHex is 64 characters")
        #expect(upperKeyHex != lowerKeyHex, "test premise: the key hex has letters, so its case differs")

        let created = try Migrator.openRaw(path: path, keyHex: lowerKeyHex)
        try Migrator.exec(
            created, sql: "CREATE TABLE t (v INTEGER); INSERT INTO t VALUES (43);", step: "create")
        sqlite3_close_v2(created)

        let reopened = try Migrator.openRaw(path: path, keyHex: upperKeyHex)
        defer { sqlite3_close_v2(reopened) }
        let values = try storedValues(reopened)
        #expect(values == [43], "read back \(values) with the uppercase key")
    }
}

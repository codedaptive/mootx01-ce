// CipherKeyingFailureTests.swift
//
// The keying failure detail of the keyed-open cipher check (ruling R-245), test vectors V9 and
// V10 (the rules are SPEC § 5.0, § 6 and § 7). The Rust port carries each test under the
// snake_case form of its Swift name (R-14 twins) and keeps the same vector id in each doc comment.
//
// The keying error. A denied `PRAGMA key` throws `sqlite(step: "keying", ...)` whose detail carries the
// SQLite result codes (`rc=23 extended=23`) and never the key (V9). The test denies the pragma with an
// authorizer installed by a process-wide auto extension, which fires on every connection the process
// opens. So the extension acts only on a connection whose main file name carries this run's unique
// marker, it is registered for the one open and cancelled on every exit, and the suite is serialized.
// Every other connection in the process, in any suite running in parallel, is left alone.
//
// The failure detail of the status query itself (V10). A denied `PRAGMA cipher_status`, with `key` allowed,
// makes the query fail at prepare, so `openRaw` throws `sqlite(step: "cipher status", ...)` carrying
// `rc=23 extended=23` and no key text. That is the same authorizer discipline V9 uses, with a different pragma.
//
// Default lane and key-file lane: unfenced. Run through make:
//
//   make test-one DIR=packages/libs/EstateEncryption
//
// Every test works in a fresh temporary directory and removes it on exit, pass or fail.

import Foundation
import SQLCipher
import Testing
@testable import EstateEncryption
import EstateEncryptionTestSupport

private typealias Migrator = EstateEncryptionMigrator
private typealias MigrationError = EstateEncryptionMigrator.MigrationError

/// The marker this run puts in the file name of the one database whose key pragma is denied. It is
/// unique per process, so no other suite's estate can carry it. The auto extension below is a C
/// function and captures nothing, so the marker lives in a global.
private let denyKeyMarker = "k334-deny-key-\(UUID().uuidString)"

/// The authorizer: denies `PRAGMA key` and allows everything else. It returns `SQLITE_DENY` for the
/// pragma named `key`, which makes the statement fail with `SQLITE_AUTH` (23).
private func denyKeyPragma(
    _: UnsafeMutableRawPointer?, _ action: Int32, _ name: UnsafePointer<CChar>?,
    _: UnsafePointer<CChar>?, _: UnsafePointer<CChar>?, _: UnsafePointer<CChar>?
) -> Int32 {
    if action == SQLITE_PRAGMA, let name, String(cString: name) == "key" {
        return SQLITE_DENY
    }
    return SQLITE_OK
}

/// The auto extension. SQLite calls it on every connection the process opens while it is registered.
/// It installs `denyKeyPragma` only when the connection's main file name carries `denyKeyMarker`, and
/// returns `SQLITE_OK` having done nothing for every other connection.
private func installKeyDenialOnMarkedConnection(
    _ db: OpaquePointer?,
    _: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?,
    _: UnsafeRawPointer?
) -> Int32 {
    guard let path = sqlite3_db_filename(db, "main"),
          String(cString: path).contains(denyKeyMarker) else {
        return SQLITE_OK
    }
    return sqlite3_set_authorizer(db, denyKeyPragma, nil)
}

/// Reads the live SQLite initialisation before a test registers an auto extension. `sqlite3_auto_extension`
/// calls `sqlite3_initialize()` itself, so registration must come after the cached `static let` has run:
/// that read is the zone's one `sqlite3_initialize()`, and every open takes it too. The `#require` also
/// fails the test here, with the recorded code, when that initialisation failed.
private func liveInitialisationFirst() throws {
    try #require(
        Migrator.sqliteInitializeResult == SQLITE_OK,
        "SQLite did not initialise before the auto extension was registered: rc \(Migrator.sqliteInitializeResult)")
}

/// Runs `body` with the key-denying auto extension registered, and cancels it on every exit. The
/// extension is registered for this one call and nothing longer, so a connection another suite opens
/// meanwhile meets an extension that leaves it alone.
private func withKeyPragmaDenied<T>(_ body: () throws -> T) throws -> T {
    let entry: @convention(c) (
        OpaquePointer?, UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?, UnsafeRawPointer?
    ) -> Int32 = installKeyDenialOnMarkedConnection
    let erased = unsafeBitCast(entry, to: (@convention(c) () -> Void).self)
    try liveInitialisationFirst()
    try #require(sqlite3_auto_extension(erased) == SQLITE_OK)
    defer { sqlite3_cancel_auto_extension(erased) }
    return try body()
}

/// The authorizer for V10: denies `PRAGMA cipher_status` and allows everything else, `key` included. The
/// status query is then refused at prepare, with `SQLITE_AUTH` (23).
private func denyCipherStatusPragma(
    _: UnsafeMutableRawPointer?, _ action: Int32, _ name: UnsafePointer<CChar>?,
    _: UnsafePointer<CChar>?, _: UnsafePointer<CChar>?, _: UnsafePointer<CChar>?
) -> Int32 {
    if action == SQLITE_PRAGMA, let name, String(cString: name) == "cipher_status" {
        return SQLITE_DENY
    }
    return SQLITE_OK
}

/// The auto extension for V10. It installs `denyCipherStatusPragma` only on a connection whose main file
/// name carries `denyKeyMarker`, and returns `SQLITE_OK` having done nothing for every other connection.
private func installCipherStatusDenialOnMarkedConnection(
    _ db: OpaquePointer?,
    _: UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?,
    _: UnsafeRawPointer?
) -> Int32 {
    guard let path = sqlite3_db_filename(db, "main"),
          String(cString: path).contains(denyKeyMarker) else {
        return SQLITE_OK
    }
    return sqlite3_set_authorizer(db, denyCipherStatusPragma, nil)
}

/// Runs `body` with the cipher-status-denying auto extension registered, and cancels it on every exit,
/// exactly as `withKeyPragmaDenied` does for `key`.
private func withCipherStatusPragmaDenied<T>(_ body: () throws -> T) throws -> T {
    let entry: @convention(c) (
        OpaquePointer?, UnsafeMutablePointer<UnsafeMutablePointer<CChar>?>?, UnsafeRawPointer?
    ) -> Int32 = installCipherStatusDenialOnMarkedConnection
    let erased = unsafeBitCast(entry, to: (@convention(c) () -> Void).self)
    try liveInitialisationFirst()
    try #require(sqlite3_auto_extension(erased) == SQLITE_OK)
    defer { sqlite3_cancel_auto_extension(erased) }
    return try body()
}

/// A refused keying reports why, with the SQLite result codes and no key. Serialized, and the
/// denial acts only on a file carrying `denyKeyMarker`, so nothing running in parallel is denied.
@Suite("Keying failure detail", .serialized)
struct CipherKeyingFailureTests {

    /// V9. With `PRAGMA key` denied, `openRaw` with a valid key throws
    /// `sqlite(step: "keying", detail)`. The detail carries `rc=23` and `extended=23` and holds the
    /// key hex in neither letter case. Once the extension is cancelled, the same call on the same path
    /// succeeds, so the denial was the extension's doing and nothing else's.
    @Test func aDeniedKeyPragmaThrowsKeyingWithResultCodesAndNoKeyText() throws {
        let dir = try makeScratchDirectory(prefix: "ee-cipherstatus")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("\(denyKeyMarker).sqlite").path
        let keyHex = Migrator.keyHex(Data(repeating: 0xAB, count: 32))
        #expect(keyHex != keyHex.uppercased(), "test premise: the key hex has letters, so its case differs")

        let thrown = try withKeyPragmaDenied {
            thrownBy {
                let db = try Migrator.openRaw(path: path, keyHex: keyHex)
                sqlite3_close_v2(db)
            }
        }
        guard case .sqlite(let step, let detail)? = thrown as? MigrationError else {
            Issue.record("expected sqlite(step: \"keying\", ...), got \(describeThrown(thrown))")
            return
        }
        #expect(step == "keying", "step \(step), detail \(detail)")
        #expect(detail.contains("rc=23"), "detail: \(detail)")
        #expect(detail.contains("extended=23"), "detail: \(detail)")
        #expect(!detail.contains(keyHex), "the detail carries the key hex in lower case: \(detail)")
        #expect(!detail.contains(keyHex.uppercased()), "the detail carries the key hex in upper case: \(detail)")
        #expect(
            !detail.lowercased().contains("abababab"),
            "the detail carries part of the key: \(detail)")
        #expect(
            !detail.contains("PRAGMA") && !detail.contains("x'"),
            "the detail carries the SQL: \(detail)")

        let size = byteCount(atPath: path)
        #expect(size == nil || size == 0, "a denied keying left \(size ?? -1) bytes at \(path)")

        // The extension is cancelled now: the same open succeeds, and the key hex is valid.
        let reopened = try Migrator.openRaw(path: path, keyHex: keyHex)
        sqlite3_close_v2(reopened)
    }

    /// V10. With `PRAGMA cipher_status` denied and `key` allowed, `openRaw` with a valid key throws
    /// `sqlite(step: "cipher status", detail)`: the status query itself fails, so nothing is decided from
    /// it. The detail carries `rc=23 extended=23` (SQLITE_AUTH) and holds the key hex in neither letter
    /// case, nor the SQL. No page is written: the path is absent or zero bytes.
    @Test func aDeniedCipherStatusPragmaThrowsCipherStatusWithResultCodesAndNoKeyText() throws {
        let dir = try makeScratchDirectory(prefix: "ee-cipherstatus")
        defer { try? FileManager.default.removeItem(at: dir) }
        let path = dir.appendingPathComponent("\(denyKeyMarker).sqlite").path
        let keyHex = Migrator.keyHex(Data(repeating: 0xAB, count: 32))
        #expect(keyHex != keyHex.uppercased(), "test premise: the key hex has letters, so its case differs")

        let thrown = try withCipherStatusPragmaDenied {
            thrownBy {
                let db = try Migrator.openRaw(path: path, keyHex: keyHex)
                sqlite3_close_v2(db)
            }
        }
        guard case .sqlite(let step, let detail)? = thrown as? MigrationError else {
            Issue.record("expected sqlite(step: \"cipher status\", ...), got \(describeThrown(thrown))")
            return
        }
        #expect(step == "cipher status", "step \(step), detail \(detail)")
        #expect(detail.contains("rc=23 extended=23"), "detail: \(detail)")
        #expect(!detail.contains(keyHex), "the detail carries the key hex in lower case: \(detail)")
        #expect(!detail.contains(keyHex.uppercased()), "the detail carries the key hex in upper case: \(detail)")
        #expect(
            !detail.lowercased().contains("abababab"),
            "the detail carries part of the key: \(detail)")
        #expect(
            !detail.contains("PRAGMA") && !detail.contains("x'"),
            "the detail carries the SQL: \(detail)")

        let size = byteCount(atPath: path)
        #expect(size == nil || size == 0, "a denied status query left \(size ?? -1) bytes at \(path)")

        // The extension is cancelled now: the same open succeeds, so the denial was the extension's doing.
        let reopened = try Migrator.openRaw(path: path, keyHex: keyHex)
        sqlite3_close_v2(reopened)
    }
}

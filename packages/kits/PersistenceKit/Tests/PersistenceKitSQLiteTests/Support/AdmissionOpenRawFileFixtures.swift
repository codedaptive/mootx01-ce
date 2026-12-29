// AdmissionOpenRawFileFixtures.swift
// AdmissionOpenTests setup: raw-connection fixtures and file readers that bypass the code under test.

import CryptoKit
import Foundation
import PersistenceKit
@testable import PersistenceKitSQLite
import PersistenceKitSQLiteConfig
import PersistenceKitTestSupport
import SQLCipher
import SubstrateTypes
import Testing

/// Runs fixture SQL on a raw connection to `url`, creating the file if needed.
/// `keyHex` keys the connection first. `keepWALFramesOnClose` sets
/// SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE before the close, so a WAL connection's
/// frames stay in `-wal` as a crashed writer's would. `statements` are fixed test
/// literals, never input.
func rawFixture(
    at url: URL, keyHex: String? = nil, keepWALFramesOnClose: Bool = false, _ statements: [String]
) throws {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
    guard rc == SQLITE_OK, let db else {
        sqlite3_close(db)
        throw StorageError.backendError(underlying: "fixture open failed: \(rc)")
    }
    defer { sqlite3_close(db) }
    var all = statements
    if let keyHex { all.insert("PRAGMA key = \"x'\(keyHex)'\";", at: 0) }
    for sql in all {
        guard sqlite3_exec(db, sql, nil, nil, nil) == SQLITE_OK else {
            throw StorageError.backendError(underlying: "fixture: \(String(cString: sqlite3_errmsg(db)))")
        }
    }
    if keepWALFramesOnClose {
        let setRC = persistencekit_sqlite_set_no_ckpt_on_close(db, 1)
        guard setRC == SQLITE_OK else {
            throw StorageError.backendError(underlying: "fixture: NO_CKPT_ON_CLOSE failed: \(setRC)")
        }
    }
}

/// The text of the first column of the first row `sql` returns on a raw
/// read-only connection to `url`, or nil when there is no row.
func rawText(_ sql: String, at url: URL) throws -> String? {
    var db: OpaquePointer?
    let rc = try SQLiteOpen.sqliteOpenV2(url.path, &db, SQLITE_OPEN_READONLY, nil)
    defer { sqlite3_close(db) }
    guard rc == SQLITE_OK, let db else {
        throw StorageError.backendError(underlying: "raw read-only open failed: \(rc)")
    }
    var statement: OpaquePointer?
    guard sqlite3_prepare_v2(db, sql, -1, &statement, nil) == SQLITE_OK else {
        throw StorageError.backendError(underlying: String(cString: sqlite3_errmsg(db)))
    }
    defer { sqlite3_finalize(statement) }
    guard sqlite3_step(statement) == SQLITE_ROW, let text = sqlite3_column_text(statement, 0) else {
        return nil
    }
    return String(cString: text)
}

/// The hex SHA-256 of the file at `path`, or nil when nothing is there.
func sha256(_ path: String) throws -> String? {
    guard FileManager.default.fileExists(atPath: path) else { return nil }
    let data = try Data(contentsOf: URL(fileURLWithPath: path))
    return SHA256.hash(data: data).map { String(format: "%02x", $0) }.joined()
}

/// Header bytes 18 and 19 (the write and read file-format versions) of the file
/// at `url`: 1 for a rollback-journal file, 2 for WAL. nil when the file is
/// shorter than 20 bytes.
func headerFormatBytes(_ url: URL) throws -> [UInt8]? {
    let data = try Data(contentsOf: url)
    guard data.count >= 20 else { return nil }
    return [data[data.startIndex + 18], data[data.startIndex + 19]]
}

/// The size in bytes of the file at `path`, or nil when nothing is there.
func fileSize(_ path: String) -> Int? {
    guard let attributes = try? FileManager.default.attributesOfItem(atPath: path) else { return nil }
    return (attributes[.size] as? NSNumber)?.intValue
}

/// Which of `-wal`, `-shm` and `-journal` exist beside `url`.
func sidecars(_ url: URL) -> [String] {
    ["-wal", "-shm", "-journal"].filter { FileManager.default.fileExists(atPath: url.path + $0) }
}

/// The names in the directory at `dir`, sorted.
func directoryListing(_ dir: URL) throws -> [String] {
    try FileManager.default.contentsOfDirectory(atPath: dir.path).sorted()
}

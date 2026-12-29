// SQLiteConnection+OpenHandle.swift
//
// The busy-timeout conversion and the shared open of a handle.

import Foundation
import EstateEncryption
import MootProductIdentity
import OSLog
import SubstrateTypes
import SQLCipher
import PersistenceKit
import PersistenceKitSQLiteConfig

extension SQLiteConnection {
    /// `seconds` as whole milliseconds for `sqlite3_busy_timeout` and
    /// `PRAGMA busy_timeout`, without a trapping conversion (house style: no
    /// unguarded narrowing). A finite value in range truncates toward zero, as
    /// `Int(_:)` does; zero, negatives and NaN give 0, which SQLite treats as "no
    /// busy handler", as it treats any non-positive value; values at or past
    /// `Int32.max` milliseconds (about 24.8 days), +infinity included, give `Int32.max`.
    static func busyTimeoutMilliseconds(_ seconds: TimeInterval) -> Int32 {
        let milliseconds = seconds * 1000
        guard milliseconds > 0 else { return 0 }  // also false for NaN
        guard milliseconds < Double(Int32.max) else { return Int32.max }
        return Int32(milliseconds)
    }

    /// Open `path` with `flags` through `SQLiteOpen` (R-261) and turn both
    /// double-quoted-string fallbacks off before any SQL runs (S-44 / I-1: a missing
    /// declared column must fail as PostgreSQL 42703 does, not read back as its own
    /// name). Every open path calls this. A failure closes the handle and throws
    /// `backendError` whose text starts with `failurePrefix`; `fallbackMessage`
    /// stands in when SQLite returned no handle. With `nilWhenVanished`, a
    /// `SQLITE_CANTOPEN` whose system errno is `ENOENT` returns nil instead of
    /// throwing; the unix VFS reports an absent file and an absent parent directory
    /// that way, and with no extended code. Returns the open handle otherwise.
    static func openHandle(
        path: String, flags: Int32, failurePrefix: String, fallbackMessage: String,
        nilWhenVanished: Bool = false
    ) throws -> OpaquePointer? {
        var opened: OpaquePointer?
        let rc = try SQLiteOpen.sqliteOpenV2(path, &opened, flags, nil)
        guard rc == SQLITE_OK, let opened else {
            // sqlite3_system_errno is read before the close below discards the handle.
            let vanished = nilWhenVanished && rc == SQLITE_CANTOPEN
                && opened.map { sqlite3_system_errno($0) } == ENOENT
            let msg = opened.map { String(cString: sqlite3_errmsg($0)) } ?? fallbackMessage
            sqlite3_close(opened)
            if vanished { return nil }
            throw StorageError.backendError(underlying: "\(failurePrefix): \(msg)")
        }
        let dqsRC = persistencekit_sqlite_disable_dqs(opened)
        guard dqsRC == SQLITE_OK else {
            sqlite3_close(opened)
            throw StorageError.backendError(
                underlying: "\(failurePrefix): disabling double-quoted strings failed: \(String(cString: sqlite3_errstr(dqsRC))); rc=\(dqsRC)")
        }
        return opened
    }
}

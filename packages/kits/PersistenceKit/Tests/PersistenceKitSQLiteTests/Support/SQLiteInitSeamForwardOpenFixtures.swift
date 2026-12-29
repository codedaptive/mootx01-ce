// SQLiteInitSeamForwardOpenFixtures.swift
// SQLiteInitSeamForwardTests setup: the routed open, as a comparable outcome.

import Foundation
import Synchronization
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteTestSupport
@testable import PersistenceKitSQLite

/// What one routed open did, as values a test can compare.
enum RoutedOpen: Equatable, Sendable {
    /// SQLITE_OK with a handle. The helper closes the handle before it returns.
    case opened
    /// `StorageError.sqliteInitializeFailed(rc:)` was thrown. `handleWasNil` records
    /// whether the handle the open was given stayed nil.
    case refused(rc: Int32, handleWasNil: Bool)
    /// Any other result, rendered for a failure message.
    case failed(String)
}

/// Opens `path` (read-write, created when missing) through `SQLiteOpen.sqliteOpenV2` and
/// reports what happened. Any handle the open returns is closed here, so no test holds a
/// connection.
func routedOpen(_ path: String = ":memory:") -> RoutedOpen {
    var handle: OpaquePointer?
    defer { sqlite3_close_v2(handle) }
    do {
        let rc = try SQLiteOpen.sqliteOpenV2(path, &handle, SQLITE_OPEN_READWRITE | SQLITE_OPEN_CREATE, nil)
        guard rc == SQLITE_OK, handle != nil else {
            return .failed("rc \(rc), handle nil: \(handle == nil)")
        }
        return .opened
    } catch StorageError.sqliteInitializeFailed(rc: let rc) {
        return .refused(rc: rc, handleWasNil: handle == nil)
    } catch {
        return .failed(String(describing: error))
    }
}

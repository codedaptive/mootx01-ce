// StorageOpenErrorFixtures.swift
// SQLiteOpenRoutingTests and SQLiteInitSeamForwardTests setup: the storage-open error, error capture and its printable form.

import Foundation
import Testing
import SQLCipher
import PersistenceKit
import PersistenceKitTestSupport
import PersistenceKitSQLiteTestSupport
@testable import PersistenceKitSQLite

/// The error `SQLiteStorage(configuration:)` throws for a database at `url`, or nil when it opens.
/// A storage it opens is released here, which closes its connection, so no test leaks one.
func storageOpenError(_ url: URL) -> (any Error)? {
    do {
        _ = try SQLiteStorage(configuration: EstateConfiguration(
            estateID: UUID(),
            backend: .sqlite(url: url, busyTimeout: 5.0)))
        return nil
    } catch {
        return error
    }
}

/// Captures a production call's error without changing its type or description.
func errorThrown(_ operation: () throws -> Void) -> (any Error)? {
    do {
        try operation()
        return nil
    } catch {
        return error
    }
}

/// A printable form of what a helper returned, for a failure message.
func describeThrown(_ thrown: (any Error)?) -> String {
    thrown.map { String(describing: $0) } ?? "no error"
}

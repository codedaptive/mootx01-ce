// ThrownStorageErrorFixtures.swift
// Setup shared by several suites of this target: the reader for the StorageError a call throws.

import Foundation
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport
import SQLCipher
import Testing

/// The `StorageError` that `body` throws. nil when `body` returns, or when it
/// throws some other error, which is recorded as an issue.
func thrownStorageError(_ body: () async throws -> Void) async -> StorageError? {
    do {
        try await body()
        return nil
    } catch let error as StorageError {
        return error
    } catch {
        Issue.record("expected a StorageError, got \(error)")
        return nil
    }
}

// SQLiteStorage+BulkWriteOptions.swift
//
// `withBulkWrites(options:_:)` on the SQLite backend (see
// `Storage.withBulkWrites(options:_:)`). The bracket's state lives on the
// backend (SQLiteBackend.swift, SQLiteBackend+BulkWriteDurability.swift);
// this file orders entry, `body` and close, and decides which error the
// caller sees.

import PersistenceKit

extension SQLiteStorage {

    /// Open the bracket with `options`, run `body`, then close it however
    /// `body` ended: the close restores a saved synchronous level (a failed
    /// restore stays pending and the next write's admission check retries
    /// it), the resting threshold, and checkpoints with TRUNCATE. A failed
    /// entry runs no `body`. On success a close error is the call's. On
    /// failure the caller sees `body`'s error, unless the restore failed:
    /// then the restore's `backendError` with `body`'s error appended. The close waits for another task's open transaction to
    /// end (see `SQLiteBackend.exitBulkWrites`), and so does an opted-in
    /// outermost entry (`SQLiteBackend.enterBulkWrites(options:)`).
    public func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions,
        _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await backend.enterBulkWrites(options: options)
        let result: T
        do {
            result = try await body()
        } catch {
            try await backend.exitBulkWrites(bodyFailure: error)
            throw error
        }
        try await backend.exitBulkWrites()
        return result
    }
}

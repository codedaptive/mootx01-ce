// Storage+WriteBrackets.swift
//
// Protocol defaults of the Storage bulk-write, index-drop and WAL checkpoint
// brackets, for backends with nothing to bracket.

import Foundation

public extension Storage {
    /// Default for backends with no write-ahead log: no checkpoint policy to
    /// bound, so the bulk-write bracket is just `body`.
    func withBulkWrites<T: Sendable>(
        _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await body()
    }

    /// Default for backends that keep their indices (InMemory, PostgreSQL):
    /// `body` runs unchanged and no name is checked.
    func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await body()
    }

    /// Default for backends with no write-ahead log: no checkpoint to defer.
    func withDeferredCheckpoints<T: Sendable>(
        walPages: Int, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await body()
    }

    /// Default for backends with no write-ahead log: nothing to checkpoint,
    /// so the answer is `WalCheckpointResult.noWAL`.
    func checkpointWAL(mode: WalCheckpointMode) async throws -> WalCheckpointResult {
        .noWAL
    }
}

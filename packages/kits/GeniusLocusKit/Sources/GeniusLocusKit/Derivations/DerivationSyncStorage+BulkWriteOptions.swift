// DerivationSyncStorage+BulkWriteOptions.swift
//
// Forwards the options overload of the bulk-write bracket so a caller's opt-in
// reaches the base; the protocol default would drop `options` and run the plain bracket.

import PersistenceKit

extension DerivationSyncStorage {
    /// Runs `body` in the base's bracket with the caller's `options`.
    public func withBulkWrites<T: Sendable>(
        options: BulkWriteOptions, _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withBulkWrites(options: options, body)
    }
}

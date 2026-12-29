// DerivationSyncStorage+WithIndicesDropped.swift
//
// Forwards the index window so the base's own window runs with the caller's
// names; the protocol default runs `body` with the base's indices kept and no
// name checked.

import PersistenceKit

extension DerivationSyncStorage {
    /// Runs `body` inside the base's window with the named indices dropped.
    public func withIndicesDropped<T: Sendable>(
        _ names: [String], _ body: @Sendable () async throws -> T
    ) async throws -> T {
        try await base.withIndicesDropped(names, body)
    }
}

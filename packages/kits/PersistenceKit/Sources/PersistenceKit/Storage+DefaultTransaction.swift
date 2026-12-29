// Storage+DefaultTransaction.swift
//
// The protocol default of `Storage.transaction(_:)`: read-committed isolation.

import Foundation

public extension Storage {
    /// Default isolation is read-committed.
    func transaction<T: Sendable>(
        _ block: @Sendable (any StorageTransaction) async throws -> T
    ) async throws -> T {
        try await transaction(isolation: .readCommitted, block)
    }
}

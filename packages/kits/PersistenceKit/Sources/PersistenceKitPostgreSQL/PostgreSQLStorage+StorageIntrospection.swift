// PostgreSQLStorage+StorageIntrospection.swift
//
// PostgreSQLStorage StorageIntrospection conformance.

import Foundation
import SubstrateTypes
import PersistenceKit
@preconcurrency import PostgresNIO
import Logging

// MARK: - StorageIntrospection

extension PostgreSQLStorage: StorageIntrospection {
    public func stats(now: Date) async throws -> StorageStats {
        try await withPostgresRedaction(pool.secretForms) { try await backend.storageStats(now: now) }
    }
}

// SQLiteStorage+StorageIntrospection.swift
//
// SQLiteStorage's StorageIntrospection conformance.

import Foundation
import SQLCipher
import PersistenceKit
import EstateEncryption
import SubstrateTypes

// MARK: - StorageIntrospection

extension SQLiteStorage: StorageIntrospection {
    /// Capture a point-in-time snapshot of SQLite backend health.
    ///
    /// Sources each field via read-only PRAGMAs against the live connection.
    /// The backend actor serializes the PRAGMA reads so results are consistent
    /// within a single call (no other operation can interleave on the actor).
    public func stats(now: Date) async throws -> StorageStats {
        try await backend.storageStats(now: now)
    }
}

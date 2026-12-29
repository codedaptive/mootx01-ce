// ConformanceStorageFixtures.swift

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitReplication
import PersistenceKitTestSupport

// MARK: - Storage factories

/// InMemory storage opened with the synthetic schema.
func makeConformanceInMemory(estateID: UUID = UUID()) async throws -> InMemoryStorage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: estateID,
        backend: .inMemory
    ))
    try await storage.open(schema: SyntheticSchema.declaration)
    return storage
}

/// SQLite storage opened with the synthetic schema in the test's scratch directory.
func makeConformanceSQLite(estateID: UUID = UUID()) async throws -> SQLiteStorage {
    let url = PersistenceScratchDirectory.url("replication-test.sqlite")
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: estateID,
        backend: .sqlite(url: url)
    ))
    try await storage.open(schema: SyntheticSchema.declaration)
    return storage
}

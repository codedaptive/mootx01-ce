// IncrementalStorageFixtures.swift

import Testing
import Foundation
import SQLCipher
import PersistenceKitTestSupport
import SubstrateTypes
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
// @testable import for dirtySet (internal) and DirtySet.accumulate/count inspection.
@testable import PersistenceKitReplication

// MARK: - Storage factories

func makeIncrementalInMemory(estateID: UUID = UUID()) async throws -> InMemoryStorage {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: estateID,
        backend: .inMemory
    ))
    try await storage.open(schema: IncSyntheticSchema.declaration)
    return storage
}

func makeIncrementalSQLite(estateID: UUID = UUID()) async throws -> (SQLiteStorage, URL) {
    let url = PersistenceScratchDirectory.url("inc-replication-test.sqlite")
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: estateID,
        backend: .sqlite(url: url)
    ))
    try await storage.open(schema: IncSyntheticSchema.declaration)
    return (storage, url)
}

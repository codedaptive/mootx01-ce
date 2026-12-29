// DatasetStorageFixtures.swift

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - Helpers

/// Fresh InMemoryStorage backed by a random estateID. No `open` needed for
/// DatasetStore tests: `createDatasetTable` directly mutates `state.tables`,
/// which is initialized in `InMemoryStateActor.init` without requiring
/// `openSchema` to be called first.
func makeInMemory() -> InMemoryStorage {
    InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory
    ))
}

/// Fresh SQLiteStorage backed by a unique temp-dir file.
/// The SQLite connection is opened in `SQLiteStorage.init` — no `open`
/// needed for DatasetStore tests because dataset DDL uses direct
/// `CREATE TABLE IF NOT EXISTS`, not the schema-migration path.
func makeSQLite() throws -> SQLiteStorage {
    let dbURL = PersistenceScratchDirectory.url("dataset.sqlite")
    return try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: dbURL, busyTimeout: 5.0)
    ))
}

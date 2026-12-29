// CorruptReadBackStorageFixtures.swift
// CorruptReadBackTests setup: the storage.

import Testing
import Foundation
import SubstrateTypes
import PersistenceKit
import PersistenceKitSQLite
import PersistenceKitTestSupport

// MARK: - Helpers

func corruptReadBackMakeStorage() throws -> (SQLiteStorage, URL) {
    let dbURL = PersistenceScratchDirectory.url("test.sqlite")
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: dbURL, busyTimeout: 5.0)
    ))
    return (storage, dbURL)
}

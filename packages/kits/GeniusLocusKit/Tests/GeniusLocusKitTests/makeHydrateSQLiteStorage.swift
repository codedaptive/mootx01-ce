// makeHydrateSQLiteStorage.swift
// Temp SQLite storage shared by the hydrate, vector-sidecar and matrix-record suites;
// design notes are in HydrateRoundTripTests.swift.

import Foundation
import PersistenceKit
import PersistenceKitSQLite

/// Create a SQLite storage at a temp path and return the storage + URL for cleanup.
/// The storage is NOT pre-opened with a schema — the GLK lifecycle does that.
func makeHydrateSQLiteStorage() throws -> (SQLiteStorage, URL) {
    let dir = TestScratch.directory
    let url = dir.appendingPathComponent("glk-hydrate-test-\(UUID().uuidString).sqlite")
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url)
    ))
    return (storage, url)
}

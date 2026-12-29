// sqliteStorageAt.swift
// SQLite estate storage at a given URL, for the encoder activation and
// embedding-provider consumption suites (close + reopen on one file).

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

/// Open (or create) a SQLite-backed estate storage at `url`.
/// Can be called multiple times on the same URL to get independent connection
/// objects to the same on-disk database — required for close + reopen.
func sqliteStorageAt(_ url: URL) throws -> any Storage {
    // EstateConfiguration.estateID is a placeholder; the authoritative
    // estate UUID lives in the manifest table written by DrawerStore.
    try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url, busyTimeout: 5.0)))
}

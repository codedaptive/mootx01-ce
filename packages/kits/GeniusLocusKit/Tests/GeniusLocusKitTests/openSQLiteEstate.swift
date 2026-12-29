// openSQLiteEstate.swift
// Creates and opens a persistent SQLite-backed estate in a given directory, for
// the dreaming queue and signal queue suites.

import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
@testable import GeniusLocusKit

/// Open a persistent SQLite-backed estate at `dir/estate.sqlite` and return the
/// kit, handle, and storage. Uses `LocusKit.Estate.create + kit.open`.
func openSQLiteEstate(at dir: URL, ownerIdentifier: String) async throws
    -> (GeniusLocusKit, EstateHandle, SQLiteStorage)
{
    let estateURL = dir.appendingPathComponent("estate.sqlite")
    let storage = try SQLiteStorage(configuration: EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: estateURL)
    ))
    let owner = OwnerCredentials(ownerIdentifier: ownerIdentifier)
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: fixedReferenceTime)
    let kit = GeniusLocusKit()
    // Temp-dir SQLite counts as durable, so the backend-keyed default would
    // mint into the real login keychain — keep test identities in memory.
    let handle = try await kit.open(
        storage: storage, owner: owner,
        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: fixedReferenceTime)
    return (kit, handle, storage)
}

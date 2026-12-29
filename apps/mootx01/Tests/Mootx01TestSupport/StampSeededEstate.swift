// StampSeededEstate.swift
//
// The daemon's host prepares an existing estate through the migration
// catalog, which refuses a database with no format stamp. A test that seeds an
// estate through LocusKit alone gives it the current layout and stamp here, as
// the host's own first open would, so the host then opens a stamped estate.

import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit

/// Give the estate seeded on `storage` the catalog's current layout and format
/// stamp, through a GeniusLocusKit open that is closed again. `newDatabase` was
/// minted from the same database path before `storage` opened it
/// (`EstateDatabaseClassifier.sqliteFile(at:)`). The kit's close closes
/// `storage` with the estate, so the seed is finished when this returns.
public func stampSeededEstate(
    storage: any Storage,
    newDatabase: NewEstateDatabase,
    owner: OwnerCredentials
) async throws {
    let kit = GeniusLocusKit()
    let handle = try await kit.open(
        storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), federate: false,
        now: testNow)
    do {
        _ = try await GLKMigrationCatalog.createCurrentLayout(
            kit: kit, handle: handle, newDatabase: newDatabase, now: testNow)
    } catch {
        try? await kit.close(handle)
        throw error
    }
    try await kit.close(handle)
}

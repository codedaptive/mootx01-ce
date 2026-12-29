import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitSQLite

/// Open (or create) an estate at the given URL and return it. A new database is
/// first created and given the catalog's current layout and stamp on its own
/// storage, which that pass closes, so the estate host later opens a stamped
/// estate; a reopen mints no token and skips the pass.
public func openEstate(at url: URL) async throws -> Estate {
    let config = EstateConfiguration(
        estateID: UUID(),
        backend: .sqlite(url: url, busyTimeout: 5.0)
    )
    let owner = OwnerCredentials(ownerIdentifier: "review-test-seeder")
    if let newDatabase = try EstateDatabaseClassifier.sqliteFile(at: url) {
        let seed = try SQLiteStorage(configuration: config)
        _ = try await Estate.create(storage: seed, owner: owner, now: testNow)
        try await stampSeededEstate(storage: seed, newDatabase: newDatabase, owner: owner)
        await seed.close()
    }
    let storage = try SQLiteStorage(configuration: config)
    return try await Estate.open(
        storage: storage,
        owner: owner,
        identityKeyStore: InMemoryEstateIdentityKeyStore(),
        now: testNow
    )
}

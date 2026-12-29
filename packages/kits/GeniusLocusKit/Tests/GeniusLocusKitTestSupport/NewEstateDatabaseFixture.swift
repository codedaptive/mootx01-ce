// NewEstateDatabaseFixture.swift (GeniusLocusKitTestSupport)
//
// Shared through this support target by the GeniusLocusKit test targets that
// create estates.
//
// The classifier's token for a test fixture that creates an estate. The
// creation entries (`GLKMigrationCatalog.createCurrentLayout` and
// `GeniusLocusKit.provision`) take the `NewEstateDatabase` the classifier
// minted, and the classifier mints it only for a database no store has opened
// yet (S-195, S-234). A fixture therefore takes the token from its storage first,
// then creates the estate on it.

import GeniusLocusKit
import PersistenceKit

/// The classification a fixture got when it expected a new database.
struct NotANewEstateDatabase: Error {
    let state: EstateDatabaseState
}

/// The token for a storage no store has opened yet. Throws on anything else:
/// a fixture that takes it after the store opened is a fixture bug.
public func newEstateDatabase(_ storage: any Storage) async throws -> NewEstateDatabase {
    let state = try await EstateDatabaseClassifier.classify(storage: storage)
    guard case .new(let token) = state else { throw NotANewEstateDatabase(state: state) }
    return token
}

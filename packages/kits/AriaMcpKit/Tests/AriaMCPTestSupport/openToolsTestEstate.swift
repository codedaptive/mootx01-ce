import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

/// One fresh in-memory estate in `kit`, owned by `owner`, for the vault and dataset tool tests.
package func openToolsTestEstate(
    in kit: GeniusLocusKit, owner: OwnerCredentials
) async throws -> EstateHandle {
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory))
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
    return try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
}

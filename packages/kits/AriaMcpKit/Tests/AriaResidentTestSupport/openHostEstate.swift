import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

/// One fresh in-memory estate in `kit`. Each call uses its own storage, so
/// each estate has its own UUID and its own content.
package func openHostEstate(in kit: GeniusLocusKit) async throws -> EstateHandle {
    let owner = OwnerCredentials(ownerIdentifier: "estate-host-tests")
    let storage = InMemoryStorage(configuration: EstateConfiguration(
        estateID: UUID(), backend: .inMemory))
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: Date(timeIntervalSince1970: 1_700_000_000))
    return try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: Date(timeIntervalSince1970: 1_700_000_000))
}

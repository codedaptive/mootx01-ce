import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

/// One fresh in-memory estate in a new kit, for the Autonomic Governor tests.
package func makeGovernorEstate() async throws -> (GeniusLocusKit, EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "autonomic-governor-tests")
    let storage = InMemoryStorage(
        configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)
    )
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
    let handle = try await kit.open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
    return (kit, handle)
}

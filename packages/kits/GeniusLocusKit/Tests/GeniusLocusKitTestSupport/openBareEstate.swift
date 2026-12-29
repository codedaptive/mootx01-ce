import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

/// Open a fresh in-memory GLK estate without a corpus or vector store.
public func openBareEstate() async throws -> (GeniusLocusKit, EstateHandle) {
    let kit = GeniusLocusKit()
    let owner = OwnerCredentials(ownerIdentifier: "dense-lane-test-owner")
    let config = EstateConfiguration(estateID: UUID(), backend: .inMemory)
    let storage = InMemoryStorage(configuration: config)
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: testSupportEstateInstant)
    let handle = try await kit.open(storage: storage, owner: owner, now: testSupportEstateInstant)
    return (kit, handle)
}

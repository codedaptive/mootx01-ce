import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory

public func openEstate(
    owner ownerTag: String, kit: GeniusLocusKit = GeniusLocusKit(), federate: Bool = false
) async throws -> (GeniusLocusKit, EstateHandle) {
    let owner = OwnerCredentials(ownerIdentifier: "glk-topo-sig-\(ownerTag)")
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: testSupportEstateInstant)
    let handle = try await kit.open(storage: storage, owner: owner, federate: federate, now: testSupportEstateInstant)
    return (kit, handle)
}

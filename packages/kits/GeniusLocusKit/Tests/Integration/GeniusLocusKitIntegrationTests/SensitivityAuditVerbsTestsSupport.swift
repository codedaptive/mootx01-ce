import Testing
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit
import SubstrateTypes

// Shared setup for the SensitivityAuditVerbsTests suite: the one-estate opener and the storage
// remover the durable-storage refusal test calls.

extension SensitivityAuditVerbsTests {
    func openOneEstate() async throws -> (GeniusLocusKit, EstateHandle) {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "sensitivity-audit-owner")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: now)
        let handle = try await kit.open(storage: storage, owner: owner, now: now)
        return (kit, handle)
    }
}

extension GeniusLocusKit {
    func removeSensitivityAuditTestStorage(_ handle: EstateHandle) {
        storages[handle] = nil
    }
}

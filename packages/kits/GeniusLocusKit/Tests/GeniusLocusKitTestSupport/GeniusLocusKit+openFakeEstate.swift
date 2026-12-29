import Foundation
import CorpusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKit

public extension GeniusLocusKit {
    /// A really open in-memory estate (in the estate registry, with its
    /// storage and open generation), whose `encoder_models` table holds
    /// `spec` as the one active row. The registry is the open check, so a
    /// handle outside it would make every open-checked path do nothing.
    func openFakeEstate(spec: EncoderModelSpec) async throws -> EstateHandle {
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        let owner = OwnerCredentials(ownerIdentifier: "test")
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: testSupportEstateInstant)
        let handle = try await open(storage: storage, owner: owner, identityKeyStore: InMemoryEstateIdentityKeyStore(),
                                      now: testSupportEstateInstant)
        try await EncoderModelStore(storage: openStorage(handle)).upsert(.active(spec))
        return handle
    }

    func fakeLaterOpen(_ handle: EstateHandle) {
        assignDerivedRebuildGeneration(handle)
    }

    /// The state a finished `close` leaves for the lane paths: the registry
    /// entry, the storage and the open generation are gone.
    func fakeClose(_ handle: EstateHandle) {
        registry[handle] = nil
        storages[handle] = nil
        derivedRebuildGenerations[handle] = nil
    }
}

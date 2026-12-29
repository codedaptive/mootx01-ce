import Foundation
import LocusKit
import SubstrateTypes

extension GeniusLocusKit {
    func ensureFingerprintStore(for handle: EstateHandle, now: Date) async throws -> DrawerStore {
        if let store = fingerprintStores[handle] { return store }
        let storage = try openStorage(handle)
        let openGeneration = derivedRebuildGenerations[handle]
        let store = try await DrawerStore(storage: storage, frozen: matrixFrozenHandles.contains(handle), now: now)
        await store.installFactDerivationAcceptanceSource(GLKFactDerivationAcceptanceSource(storage: storage))
        guard isStillOpen(handle, since: openGeneration) else {
            throw GeniusLocusKitError.estateNotOpen(estateUUID: handle.estateUUID)
        }
        fingerprintStores[handle] = store
        return store
    }
}

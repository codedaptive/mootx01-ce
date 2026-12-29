import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    func registerProvider(_ registration: ProviderRegistration, for handle: EstateHandle, now: Int64) async throws {
        try await PreferredWorkerStore(storage: try openStorage(handle)).register(registration, now: now,
            policy: preferredWorkerConfigurations[handle]?.policy ?? .init())
    }
}

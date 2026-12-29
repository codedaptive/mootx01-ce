import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    func clearPreferredWorkerConfiguration(for handle: EstateHandle) {
        preferredWorkerConfigurations[handle] = nil
    }

    func configurePreferredWorker(_ configuration: PreferredWorkerConfiguration, for handle: EstateHandle) throws {
        _ = try estate(for: handle)
        guard !configuration.localDeviceID.isEmpty, !configuration.authorizedScopeRef.isEmpty, configuration.policy.isValid else {
            throw DerivationStoreError.invalid("empty worker identity or authorized scope")
        }
        // The device id is every envelope's `producerDeviceId`.
        try GeniusLocusKitError.requireASCII(configuration.localDeviceID, setting: "localDeviceId")
        preferredWorkerConfigurations[handle] = configuration
        dutyBatchRan(.factExtraction, in: handle)
        dutyBatchRan(.latticeScore, in: handle)
    }
}

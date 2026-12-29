import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    func preferredWorkerContext(for handle: EstateHandle, taskID: String) async throws -> PreferredWorkerContext? {
        guard registry[handle] != nil, let configuration = preferredWorkerConfigurations[handle],
              let storage = storages[handle] else { return nil }
        let override = try await preferenceTable(for: handle)
            .setting(EstateSettingKeys.deviceExecutionPrefix + configuration.localDeviceID + "." + taskID)
        let feature = try await featurePreference(taskID: taskID, for: handle)
        let device = try override.map { try JSONDecoder().decode(DeviceExecutionPreference.self, from: Data($0.utf8)) }
            ?? DeviceExecutionPreference(deviceID: configuration.localDeviceID, taskID: taskID, localBudget: configuration.resourceClass)
        return PreferredWorkerContext(configuration: configuration, store: PreferredWorkerStore(storage: storage), feature: feature, device: device, localExecutionInput: localExecutionInputProviders[handle])
    }
}

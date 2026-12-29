import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// Every stored feature and device-execution preference row, with the
    /// defaults (`FeaturePreference.absent(taskID:)`) filled in for the two
    /// known tasks. An absent feature default is encoded with keys sorted at
    /// every level, so its bytes are the same on every run and in both ports.
    func workerPreferences(for handle: EstateHandle) async throws -> [String: String] {
        let table = try preferenceTable(for: handle)
        var values = try await table.settings(prefix: EstateSettingKeys.featurePreferencePrefix)
        values.merge(try await table.settings(prefix: EstateSettingKeys.deviceExecutionPrefix)) { _, stored in stored }
        // A plain JSONEncoder leaves key order unspecified. No slash appears in
        // these values, so `.withoutEscapingSlashes` would change nothing.
        let sortedEncoder = JSONEncoder()
        sortedEncoder.outputFormatting = [.sortedKeys]
        for task in ["fact-extraction", "lattice-score"] {
            let key = "feature_preference." + task
            if values[key] == nil {
                values[key] = String(decoding: try sortedEncoder.encode(FeaturePreference.absent(taskID: task)), as: UTF8.self)
            }
            if let config = preferredWorkerConfigurations[handle] {
                let key = "device_execution." + config.localDeviceID + "." + task
                if values[key] == nil {
                    values[key] = String(decoding: try JSONEncoder().encode(DeviceExecutionPreference(
                        deviceID: config.localDeviceID, taskID: task, localBudget: config.resourceClass)), as: UTF8.self)
                }
            }
        }
        return values
    }
}

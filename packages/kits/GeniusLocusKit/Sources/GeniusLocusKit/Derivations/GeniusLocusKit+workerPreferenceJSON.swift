import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    func workerPreferenceJSON(key: String, for handle: EstateHandle) async throws -> String? {
        guard key.hasPrefix("feature_preference.") || key.hasPrefix("device_execution.") else {
            throw DerivationStoreError.invalid("unknown worker preference")
        }
        return try await preferenceTable(for: handle).setting(key)
    }
    /// Validate a preferred-worker preference's JSON against its key and store
    /// it; `now` stamps the row.
    func setWorkerPreferenceJSON(key: String, value: String, for handle: EstateHandle, now: Date) async throws {
        if key.hasPrefix("feature_preference.") {
            let preference = try JSONDecoder().decode(FeaturePreference.self, from: Data(value.utf8))
            guard key == "feature_preference." + preference.taskID else { throw DerivationStoreError.invalid("preference identity mismatch") }
            try await setFeaturePreference(preference, for: handle, now: now)
        } else if key.hasPrefix("device_execution.") {
            let preference = try JSONDecoder().decode(DeviceExecutionPreference.self, from: Data(value.utf8))
            guard key == "device_execution." + preference.deviceID + "." + preference.taskID else { throw DerivationStoreError.invalid("preference identity mismatch") }
            try await setDeviceExecutionPreference(preference, for: handle, now: now)
        } else { throw DerivationStoreError.invalid("unknown worker preference") }
    }
}

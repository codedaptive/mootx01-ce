import Foundation
import FactExtractionKit
import LatticeLib
import QueueKit
import SubstrateTypes
import LocusKit
import PersistenceKit

public extension GeniusLocusKit {
    /// Store a device-execution preference in the preferences table's
    /// `device_execution.<deviceId>.<taskId>` row; `now` stamps it.
    func setDeviceExecutionPreference(_ preference: DeviceExecutionPreference, for handle: EstateHandle, now: Date) async throws {
        guard !preference.deviceID.isEmpty, !preference.taskID.isEmpty,
              preference.remoteWaitMillis >= 0, preference.remoteWaitMillis <= 30 * 86_400_000 else {
            throw DerivationStoreError.invalid("invalid device preference")
        }
        let table = try preferenceTable(for: handle)
        let raw = String(decoding: try JSONEncoder().encode(preference), as: UTF8.self)
        try await table.setSetting(EstateSettingKeys.deviceExecutionPrefix + preference.deviceID + "." + preference.taskID,
                                   to: raw, now: now)
    }
}

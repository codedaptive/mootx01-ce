// EstateSettingKeys.swift — GeniusLocusKit
//
// The estate settings' keys (the table: EstatePreferenceTable.swift).
//
// And the estate settings (`EstateSettingKeys`): the nine `EstatePreferenceKey`
// switches, `fact_confidence_floor`, `modes_config` and the preferred-worker
// families `feature_preference.<taskId>` and `device_execution.<deviceId>.<taskId>`,
// each under the key its own setter names. The readers read them here only;
// `mootx01 upgrade` carries an estate's older manifest rows in once
// (`ManifestPreferenceFold`).

import Foundation
import PersistenceKit
import SubstrateTypes

// MARK: - Estate settings

/// The estate settings: the user-owned preferences that each have their own
/// setter, stored as table rows under the key the setter names (the same key
/// string the estate manifest holds them under):
///
/// - the nine `EstatePreferenceKey` switches (`provisionPreference`);
/// - `fact_confidence_floor` (`provisionFactConfidenceFloor`);
/// - `modes_config` (`provisionModesConfig`);
/// - `feature_preference.<taskId>` and `device_execution.<deviceId>.<taskId>`
///   (the preferred-worker controls).
///
/// They sit beside the closed rows (`EstatePreferenceRow`) and the quality
/// level rows, and neither surface reads the other's keys: `values()` skips a
/// setting, and the setting writers refuse every key outside this set, so the
/// audited Jev rows keep `setJevJudge` as their only writer. `mootx01
/// upgrade` carries an estate's older manifest rows here
/// (`ManifestPreferenceFold`).
public enum EstateSettingKeys {
    /// The fact confidence floor's key (`GeniusLocusKit.factConfidenceFloorKey`).
    public static let factConfidenceFloor = "fact_confidence_floor"
    /// The modes config's key (`GeniusLocusKit.modesConfigKey`).
    public static let modesConfig = "modes_config"
    /// The prefix of a feature preference row: `feature_preference.<taskId>`.
    public static let featurePreferencePrefix = "feature_preference."
    /// The prefix of a device execution row: `device_execution.<deviceId>.<taskId>`.
    public static let deviceExecutionPrefix = "device_execution."

    /// The single-row settings, in declaration order: the nine preference keys, then
    /// the floor and the modes config.
    public static let exact: [String] = EstatePreferenceKey.allCases.map(\.rawValue) + [factConfidenceFloor, modesConfig]
    /// The keyed families' prefixes.
    public static let prefixes: [String] = [featurePreferencePrefix, deviceExecutionPrefix]

    /// Whether `key` is a setting: one of `exact`, or a family prefix followed
    /// by at least one byte (a bare prefix names nothing). Only visible ASCII
    /// (0x21-0x7E) is a setting key, and the comparison is on UTF-8 bytes, not
    /// on Swift's grapheme clusters: a combining mark or joiner after the
    /// prefix's dot would otherwise merge into it.
    public static func contains(_ key: String) -> Bool {
        let bytes = Array(key.utf8)
        guard bytes.allSatisfy({ (0x21...0x7e).contains($0) }) else { return false }
        if exact.contains(where: { Array($0.utf8) == bytes }) { return true }
        return prefixes.contains { prefix in
            let head = Array(prefix.utf8)
            return bytes.count > head.count && Array(bytes.prefix(head.count)) == head
        }
    }
}

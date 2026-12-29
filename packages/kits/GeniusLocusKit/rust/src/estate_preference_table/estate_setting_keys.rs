// EstateSettingKeys: the estate settings' keys and key families.

/// The estate settings: the user-owned preferences that each have their own
/// setter, stored as table rows under the key the setter names (the same key
/// string the estate manifest holds them under):
///
/// - the nine [`EstatePreferenceKey`](crate::estate_preference::EstatePreferenceKey)
///   switches (`provision_preference`);
/// - `fact_confidence_floor` (`provision_fact_confidence_floor`);
/// - `modes_config` (`provision_modes_config`);
/// - `feature_preference.<taskId>` and `device_execution.<deviceId>.<taskId>`
///   (the preferred-worker controls).
///
/// They sit beside the closed rows ([`EstatePreferenceRow`]) and the quality
/// level rows, and neither surface reads the other's keys: `values()` skips a
/// setting, and the setting writers refuse every key outside this set, so the
/// audited Jev rows keep `set_jev_judge` as their only writer. `mootx01
/// upgrade` carries an estate's older manifest rows here
/// (`manifest_preference_fold`).
pub struct EstateSettingKeys;

impl EstateSettingKeys {
    /// The fact confidence floor's key (`FACT_CONFIDENCE_FLOOR_KEY`).
    pub const FACT_CONFIDENCE_FLOOR: &'static str = crate::estate_preference::FACT_CONFIDENCE_FLOOR_KEY;
    /// The modes config's key (`EstateCoordinator::MODES_CONFIG_KEY`).
    pub const MODES_CONFIG: &'static str = "modes_config";
    /// The prefix of a feature preference row: `feature_preference.<taskId>`.
    pub const FEATURE_PREFERENCE_PREFIX: &'static str = "feature_preference.";
    /// The prefix of a device execution row: `device_execution.<deviceId>.<taskId>`.
    pub const DEVICE_EXECUTION_PREFIX: &'static str = "device_execution.";
    /// The keyed families' prefixes.
    pub const PREFIXES: [&'static str; 2] = [Self::FEATURE_PREFERENCE_PREFIX, Self::DEVICE_EXECUTION_PREFIX];

    /// The single-row settings, in declaration order: the nine preference keys, then
    /// the floor and the modes config.
    pub fn exact() -> Vec<&'static str> {
        crate::estate_preference::EstatePreferenceKey::ALL
            .iter()
            .map(|key| key.as_str())
            .chain([Self::FACT_CONFIDENCE_FLOOR, Self::MODES_CONFIG])
            .collect()
    }

    /// Whether `key` is a setting: one of `exact()`, or a family prefix
    /// followed by at least one byte (a bare prefix names nothing). Only
    /// visible ASCII (0x21-0x7E) is a setting key, compared byte for byte.
    pub fn contains(key: &str) -> bool {
        if !key.bytes().all(|b| (0x21..=0x7e).contains(&b)) {
            return false;
        }
        Self::exact().contains(&key) || Self::PREFIXES.iter().any(|prefix| key.starts_with(prefix) && key.len() > prefix.len())
    }
}
